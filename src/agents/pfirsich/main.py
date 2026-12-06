import datetime as dt
import logging
import sys
import threading
from pathlib import Path

import numpy as np
import torch
from torch.utils.tensorboard import SummaryWriter
from tqdm import tqdm

from agent import Agent
from environment import QualityRacingEnv

rng = np.random.default_rng(seed=0)
if torch.cuda.is_available():
    torch.cuda.set_per_process_memory_fraction(1.0, 0)

logger = logging.getLogger(__name__)

LOAD_CKPT = False
NUM_ENVS = 15
NUM_EPISODES = 1000
STEPS_PER_EPISODE = 128
TRUNCATION_STEPS = 2048
NO_PROGRESS_STEPS_BEFORE_TERMINATION = 512
RANDOM_INPUTS_AFTER_RESET = 4

OBS_SPACE = "floats"  # "2d" or "floats"
STACKED_FRAMES = 5
ACTION_FRAMES = 10
LOGGING = True

TEST = False

tuned_params = {
    "shared_net": False,
    "shared_net_depth": 4,
    "conv_layers": (8, 16, 24, 32),
    "linear_layers": (32, 16, 8),
    "learning_rate": 1e-4,
    "critic_lr": 1e-3,
    "batch_size": 64,
    "gamma": 0.99,
    "entropy_coef": 0.3,
    "gae_lambda": 0.95,
    "ppo_clip": 0.2,
    "ppo_iter": 20,
    "anneal_lr": True,
}

torch.set_default_device("cuda" if OBS_SPACE == "2d" and torch.cuda.is_available() else "cpu")


class Buffer:
    def __init__(self, buffer_size: int, obs_shape: tuple[int], act_space: tuple[int]) -> None:
        self.obs = torch.zeros((buffer_size, NUM_ENVS, *obs_shape[1:]))
        self.actions = torch.zeros((buffer_size, NUM_ENVS, *act_space[1:]))
        self.logprobs = torch.zeros((buffer_size, NUM_ENVS))
        self.rewards = torch.zeros((buffer_size, NUM_ENVS))
        self.dones = torch.zeros((buffer_size, NUM_ENVS))
        self.values = torch.zeros((buffer_size, NUM_ENVS))

        self.episode_rewards = np.zeros(NUM_ENVS)
        self.cum_rewards = np.zeros(NUM_ENVS)
        self.num_episodes = np.zeros(NUM_ENVS)
        self.lap_times = []


class QualityRacingRL:
    def __init__(
        self,
        env: QualityRacingEnv,
        agent: Agent,
        num_episodes: int,
        steps_per_episode: int = 2048,
        **kwargs: dict,
    ) -> None:

        self.env = env
        self.agent = agent
        self.num_episodes = num_episodes
        self.steps_per_episode = steps_per_episode
        self.kwargs = kwargs

        # init buffer
        self.buffer = Buffer(
            self.steps_per_episode,
            (NUM_ENVS, env.obs.obs_space * STACKED_FRAMES),
            self.env.action_space,
        )

    def train(self, *, verbose: bool = True) -> None:

        config = self.kwargs.copy()
        config["obs_space"] = OBS_SPACE
        config["num_episodes"] = self.num_episodes
        config["steps_per_episode"] = self.steps_per_episode
        config["num_envs"] = NUM_ENVS
        config["truncation_steps"] = TRUNCATION_STEPS
        config["stacked_frames"] = STACKED_FRAMES
        config["allowed_no_progress_frames"] = NO_PROGRESS_STEPS_BEFORE_TERMINATION

        if LOGGING:
            writer = SummaryWriter()

        if verbose:
            pbar = tqdm(total=self.num_episodes)

        optimizer = torch.optim.Adam(
            list(self.agent.shared_net.parameters())
            + list(self.agent.actor_mean.parameters())
            + [self.agent.actor_logstd],
            lr=self.kwargs["learning_rate"],
            eps=1e-5,
        )
        critic_optimizer = torch.optim.Adam(
            list(self.agent.shared_net.parameters()) + list(self.agent.critic.parameters()),
            lr=self.kwargs["critic_lr"],
            eps=1e-5,
        )
        if self.kwargs["anneal_lr"]:
            scheduler = torch.optim.lr_scheduler.CosineAnnealingLR(
                optimizer, T_max=self.num_episodes, eta_min=self.kwargs["learning_rate"] / 10,
            )
            critic_scheduler = torch.optim.lr_scheduler.CosineAnnealingLR(
                critic_optimizer, T_max=self.num_episodes, eta_min=self.kwargs["critic_lr"] / 10,
            )

        best_reward = -100

        for episode in range(self.num_episodes):
            # play
            self.buffer.lap_times = []
            last_obs, last_done = self.play_n_steps(self.steps_per_episode)

            # bootstrap value if not done
            with torch.no_grad():
                next_value = self.agent.get_value(last_obs).reshape(1, -1)
                advantages = torch.zeros_like(self.buffer.rewards)
                lastgaelam = 0
                for t in reversed(range(self.steps_per_episode)):
                    if t == self.steps_per_episode - 1:
                        nextnonterminal = 1.0 - last_done
                        nextvalues = next_value
                    else:
                        nextnonterminal = 1.0 - self.buffer.dones[t + 1]
                        nextvalues = self.buffer.values[t + 1]
                    delta = (
                        self.buffer.rewards[t]
                        + self.kwargs["gamma"] * nextvalues * nextnonterminal
                        - self.buffer.values[t]
                    )
                    advantages[t] = lastgaelam = (
                        delta + self.kwargs["gamma"] * self.kwargs["gae_lambda"] * nextnonterminal * lastgaelam
                    )
                returns = advantages + self.buffer.values

            # flatten the batch
            b_obs = self.buffer.obs.reshape((-1, *self.env.obs.buffered_obs.shape[1:]))
            b_logprobs = self.buffer.logprobs.reshape(-1)
            b_actions = self.buffer.actions.reshape((-1, self.env.action_space[-1]))
            b_advantages = advantages.reshape(-1)
            b_returns = returns.reshape(-1)

            # Optimizing the policy and value network
            critic_losses = []
            actor_losses = []
            entropy_losses = []
            losses = []

            b_inds = np.arange(b_obs.shape[0])
            for _ in range(self.kwargs["ppo_iter"]):
                rng.shuffle(b_inds)
                for start in range(0, b_inds.shape[0], self.kwargs["batch_size"]):
                    end = start + self.kwargs["batch_size"]
                    mb_inds = b_inds[start:end]

                    _, newlogprob, entropy, newvalue = self.agent.get_action_and_value(
                        b_obs[mb_inds],
                        b_actions[mb_inds],
                    )
                    logratio = newlogprob - b_logprobs[mb_inds]
                    ratio = logratio.exp()

                    mb_advantages = b_advantages[mb_inds]

                    # Policy loss
                    pg_loss1 = -mb_advantages * ratio
                    pg_loss2 = -mb_advantages * torch.clamp(
                        ratio,
                        1 - self.kwargs["ppo_clip"],
                        1 + self.kwargs["ppo_clip"],
                    )
                    pg_loss = torch.max(pg_loss1, pg_loss2).mean()

                    # Value loss
                    newvalue = newvalue.view(-1)
                    v_loss = 0.5 * ((newvalue - b_returns[mb_inds]) ** 2).mean()

                    entropy_loss = entropy.mean()
                    loss = pg_loss - self.kwargs["entropy_coef"] * entropy_loss + v_loss

                    # track values for logging
                    actor_losses.append(pg_loss.item())
                    critic_losses.append(v_loss.item())
                    entropy_losses.append(entropy_loss.item())
                    losses.append(loss.item())

                    critic_optimizer.zero_grad()
                    optimizer.zero_grad()

                    loss.backward()

                    critic_optimizer.step()
                    optimizer.step()

            if self.kwargs["anneal_lr"]:
                critic_scheduler.step()
                scheduler.step()

            self.agent.save("agent.ckpt")
            if self.buffer.rewards.mean() > best_reward:
                self.agent.save("best_agent.ckpt")
                best_reward = self.buffer.rewards.mean().item()

            if LOGGING:
                writer.add_scalar("loss", np.array(losses).mean(), episode)
                writer.add_scalar("policy_loss", np.array(actor_losses).mean(), episode)
                writer.add_scalar("value_loss", np.array(critic_losses).mean(), episode)
                writer.add_scalar("entropy_loss", np.array(entropy_losses).mean(), episode)

                if self.buffer.lap_times:
                    writer.add_scalar(
                        "avg_lap_times",
                        sum(self.buffer.lap_times) / len(self.buffer.lap_times),
                        episode,
                    )

            # logging
            if LOGGING:
                writer.add_scalar("avg_reward", self.buffer.rewards.mean(), episode)
                writer.add_scalar("cum_reward", self.buffer.rewards.sum(axis=0).mean(), episode)
                if any(self.buffer.num_episodes > 0):
                    writer.add_scalar(
                        "avg_ep_reward",
                        (
                            self.buffer.cum_rewards[np.argwhere(self.buffer.num_episodes > 0)]
                            / self.buffer.num_episodes[np.argwhere(self.buffer.num_episodes > 0)]
                        ).mean(),
                        episode,
                    )

            if verbose:
                pbar.update(1)
                pbar.set_description(
                    (
                        f"Avg reward: {round(self.buffer.rewards.mean().item(), 3)} "
                        f"(Best: {round(best_reward, 3)}), "
                        f"Ep. reward: {round(self.buffer.rewards.sum(axis=0).mean().item(), 3)}"
                    ),
                )

        if LOGGING:
            writer.close()
        if verbose:
            pbar.close()

    def play_n_steps(self, num_steps: int, *, deterministic: bool = False) -> tuple[torch.Tensor, torch.Tensor]:

        self.next_obs = torch.tensor(self.env.obs.buffered_obs, dtype=torch.float32)
        self.next_done = torch.zeros(NUM_ENVS)

        self.buffer.num_episodes = np.zeros(NUM_ENVS)
        self.buffer.cum_rewards = np.zeros(NUM_ENVS)
        step = 0
        while step < num_steps:
            self.buffer.obs[step] = self.next_obs
            self.buffer.dones[step] = self.next_done

            with torch.no_grad():
                action, logprob, _, value = self.agent.get_action_and_value(self.next_obs, deterministic=deterministic)

            self.next_obs, reward, terminations, truncations, infos = self.env.step(action.cpu().numpy())

            self.buffer.values[step] = value.flatten()
            self.buffer.actions[step] = action
            self.buffer.logprobs[step] = logprob
            self.buffer.rewards[step] = torch.tensor(reward, dtype=torch.float32).view(-1)

            self.next_done = np.logical_or(terminations, truncations)  # !!!
            self.next_obs, self.next_done = (
                torch.tensor(self.next_obs, dtype=torch.float32),
                torch.tensor(self.next_done, dtype=torch.float32),
            )

            # values for logging
            self.buffer.episode_rewards += reward
            done_idx = np.argwhere(self.next_done.clone().cpu())
            self.buffer.cum_rewards[done_idx] += self.buffer.episode_rewards[done_idx]
            self.buffer.num_episodes[done_idx] += 1
            self.buffer.episode_rewards[done_idx] = 0
            self.buffer.lap_times += infos["lap_times"]

            step += 1

        return self.next_obs, self.next_done


def show_games_during_training(stop_event: threading.Event, path: Path = Path("agent.ckpt")) -> None:
    env = QualityRacingEnv(
        num_envs=1,
        buffer_frames=STACKED_FRAMES,
        no_progress_steps_before_termination=NO_PROGRESS_STEPS_BEFORE_TERMINATION,
        random_inputs_after_reset=0,
        reset_after_lap_completion=True,
        action_frames=ACTION_FRAMES,
        render_mode="human",
    )
    agent = Agent(
        obs_space=env.obs.obs_space * STACKED_FRAMES,
        action_space=env.action_space[-1],
        convolutions=OBS_SPACE == "2d",
    )
    start_time = dt.datetime.now(dt.UTC)
    if TEST:
        agent.load(path)
    while not stop_event.is_set():
        if (path.exists() and path.stat().st_mtime > start_time.timestamp()) or LOAD_CKPT:
            agent.load(path)

        quality_racing_rl = QualityRacingRL(
            env,
            agent,
            num_episodes=NUM_EPISODES,
            steps_per_episode=STEPS_PER_EPISODE,
            **tuned_params,
        )
        quality_racing_rl.play_n_steps(STEPS_PER_EPISODE, deterministic=True)


if __name__ == "__main__":
    stop_event = threading.Event()
    if TEST:
        show_games_during_training(stop_event, path=Path("best_agent.ckpt"))
        sys.exit()
    thread = threading.Thread(target=show_games_during_training, args=(stop_event,))
    thread.start()

    try:
        env = QualityRacingEnv(
            base_port=34255,
            num_envs=NUM_ENVS,
            buffer_frames=STACKED_FRAMES,
            no_progress_steps_before_termination=NO_PROGRESS_STEPS_BEFORE_TERMINATION,
            random_inputs_after_reset=RANDOM_INPUTS_AFTER_RESET,
            action_frames=ACTION_FRAMES,
        )
        logger.info("Environment created...")

        agent = Agent(
            obs_space=env.obs.obs_space * STACKED_FRAMES,
            action_space=env.action_space[-1],
            convolutions=OBS_SPACE == "2d",
        )
        logger.info(
            "Agent parameters: %d",
            sum(p.numel() for p in agent.parameters() if p.requires_grad),
        )
        if LOAD_CKPT:
            agent.load("best_agent.ckpt")

        quality_racing_rl = QualityRacingRL(
            env,
            agent,
            num_episodes=NUM_EPISODES,
            steps_per_episode=STEPS_PER_EPISODE,
            **tuned_params,
        )

        logger.info("Starting Training...")
        quality_racing_rl.train(verbose=True)

    finally:
        stop_event.set()
        thread.join()
