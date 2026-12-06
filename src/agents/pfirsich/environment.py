import socket
from enum import Enum

import numpy as np

rng = np.random.default_rng(seed=0)

IP = "127.0.0.1"

OK_BYTE = 42


class ResultByte(Enum):
    NONE = 0
    CRASH = 1
    CHECKPOINT = 2
    INVALID_LAP = 3
    VALID_LAP = 4


class FloatObservation:
    def __init__(self, num_envs: int = 16, buffer_size: int = 3) -> None:
        self.num_envs = num_envs
        self.buffer_size = buffer_size

        self.obs_space = 32

        self.obs_array = np.zeros((self.num_envs, self.obs_space))

        self.obs_array = np.zeros((self.num_envs, self.obs_space))
        self.buffered_obs = np.zeros((self.num_envs, self.buffer_size * self.obs_space))

    def receive_obs(self, socket: socket.socket, env_id: int, *, roll_buffer: bool = True) -> None:
        dt = np.dtype(np.float64)
        dt = dt.newbyteorder(">")
        new_obs = np.frombuffer(socket.recv(self.obs_space * 8), dtype=dt)
        self.obs_array[env_id] = new_obs / 100

        if roll_buffer:
            self.buffered_obs[env_id, : -self.obs_space] = self.buffered_obs[env_id, self.obs_space :]
        self.buffered_obs[env_id, -self.obs_space :] = self.obs_array[env_id]


class QualityRacingEnv:
    def __init__(
        self,
        base_port: int = 34254,
        num_envs: int = 16,
        render_mode: str | None = None,
        action_frames: int = 1,
        buffer_frames: int = 1,
        no_progress_steps_before_termination: int = 256,
        random_inputs_after_reset: int = 0,
        *,
        reset_after_lap_completion: bool = False,
    ) -> None:

        self.action_space = (num_envs, 3)

        self.num_envs = num_envs

        self.num_steps = np.zeros(self.num_envs)

        self.render_mode = render_mode

        self.action_frames = action_frames
        self.buffer_frames = buffer_frames

        self.random_inputs_after_reset = random_inputs_after_reset
        self.reset_after_lap_completion = reset_after_lap_completion

        self.obs = FloatObservation(num_envs=self.num_envs, buffer_size=self.buffer_frames)

        self.terminated = np.full(self.num_envs, fill_value=False)
        self.truncated = np.full(self.num_envs, fill_value=False)
        self.reset_next_step = np.full(self.num_envs, fill_value=False)

        self.no_progress_steps_before_termination = no_progress_steps_before_termination
        self.last_rewards = np.zeros((num_envs, self.no_progress_steps_before_termination))

        self.sockets = []
        for i in range(self.num_envs):
            sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            sock.connect((IP, base_port + i))
            self.sockets.append(sock)

            # [1 byte] Show game (42 false), (69 true)
            hello_byte = 69 if self.render_mode == "human" and i == 0 else 42
            self.sockets[i].send(hello_byte.to_bytes())

            self.obs.receive_obs(self.sockets[i], i, roll_buffer=True)
            self.obs.buffered_obs[i] = np.repeat(self.obs.obs_array[i], self.buffer_frames, axis=0)

    def step(self, actions: np.array) -> tuple[np.array, np.array, np.array, np.array, dict]:
        dt = np.dtype(np.float64)
        dt = dt.newbyteorder(">")
        actions = actions.astype(dt)  # (num_envs, 3)

        rewards = np.zeros(self.num_envs)
        results = np.full(self.num_envs, -1)
        lap_times = []

        for i in range(1 if self.render_mode == "human" else self.num_envs):
            if self.reset_next_step[i]:
                self.reset(i)

        for frame in range(self.action_frames):  # execute action for action_frames steps
            for i in range(1 if self.render_mode == "human" else self.num_envs):
                if self.terminated[i] or self.truncated[i] or self.reset_next_step[i]:
                    continue

                # execute actions
                input_byte = 0
                self.sockets[i].send(input_byte.to_bytes())
                self.sockets[i].send(actions[i].tobytes())
                self.num_steps[i] += 1

            for i in range(1 if self.render_mode == "human" else self.num_envs):
                if self.terminated[i] or self.truncated[i] or self.reset_next_step[i]:
                    continue

                # result [1 byte]
                res = ResultByte(int.from_bytes(self.sockets[i].recv(1)))

                results[i] = res.value

                self.truncated[i] = self.num_steps[i] >= 6000 # TODO: make it a parameter

                rewards[i] -= 0.1
                if res == ResultByte.CRASH:  # crash / reset
                    rewards[i] -= 10
                    self.terminated[i] = True

                if res == ResultByte.CHECKPOINT:
                    rewards[i] += 10_000 / 571

                if res in [ResultByte.INVALID_LAP, ResultByte.VALID_LAP]:
                    self.truncated[i] = self.reset_after_lap_completion
                    lap_time = np.frombuffer(self.sockets[i].recv(8), dtype=dt)
                    if res == ResultByte.VALID_LAP:
                        lap_times.append(lap_time)

                # observe
                self.obs.receive_obs(
                    self.sockets[i],
                    i,
                    roll_buffer=frame == 0,
                )

        for i in range(1 if self.render_mode == "human" else self.num_envs):
            self.last_rewards[i, :-1] = self.last_rewards[i, 1:]
            self.last_rewards[i, -1] = rewards[i]
            if self.last_rewards[i].sum() < -0.1 * (self.no_progress_steps_before_termination - 1):
                self.terminated[i] = True
                rewards[i] -= 10
        self.reset_next_step = np.logical_or(self.terminated, self.truncated)

        return (
            self.obs.buffered_obs,
            rewards,
            self.terminated,
            self.truncated,
            {"res": results, "lap_times": lap_times},
        )

    def reset(self, env_id: int = 0) -> tuple[np.array, dict]:

        reset_byte = 1 if self.render_mode == "human" else 3
        self.sockets[env_id].send(reset_byte.to_bytes())  # reset lap

        # observe
        self.obs.receive_obs(self.sockets[env_id], env_id)

        self.obs.buffered_obs[env_id] = np.repeat(self.obs.obs_array[env_id], self.buffer_frames, axis=0)

        for i in range(self.random_inputs_after_reset):
            random_action = rng.random(3)
            random_action[1] = 0
            random_action[2] = random_action[2] * 2 - 1
            dt = np.dtype(np.float64)
            dt = dt.newbyteorder(">")

            input_byte = 0
            self.sockets[env_id].send(input_byte.to_bytes())
            self.sockets[env_id].send(random_action.astype(dt).tobytes())
            int.from_bytes(self.sockets[env_id].recv(1))
            self.obs.receive_obs(
                self.sockets[env_id],
                i,
                roll_buffer=False,
            )

        self.truncated[env_id] = False
        self.terminated[env_id] = False
        self.num_steps[env_id] = 0
        self.last_rewards[env_id] = np.zeros(self.last_rewards.shape[-1])

        return self.obs.buffered_obs[env_id], {}

    def close(self) -> None:
        for sock in self.sockets:
            sock.close()
