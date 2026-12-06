from typing import Union
import numpy as np

np.random.seed(0)

import torch

torch.manual_seed(0)
import torch.nn as nn
from torch.distributions.normal import Normal


class Agent(nn.Module):
    def __init__(
        self,
        obs_space: Union[tuple, int] = 12,  # tuple for convolutional input
        action_space: int = 2,
        convolutions: bool = False,
        conv_resolution: int = 64,
        shared_net: bool = False,  # whether to use a shared network for actor and critic
        shared_net_depth: int = -1,  # how many of the linear layers are shared (-1 would be all except the last)
        conv_layers: tuple = (16, 32, 64),
        linear_layers: tuple = (128, 128, 128),
        gymnasium_obs_ordering=False,
        **kwargs,
    ):
        super().__init__()

        self.params = {
            "obs_space": obs_space,
            "action_space": action_space,
            "convolutions": convolutions,
            "conv_resolution": conv_resolution,
            "shared_net": shared_net,
            "shared_net_depth": shared_net_depth,
            "conv_layers": conv_layers,
            "linear_layers": linear_layers,
        }

        self.gymnasium_obs_ordering = gymnasium_obs_ordering

        if shared_net_depth < 0:
            shared_net_depth = len(linear_layers) - 1

        def get_next_layer(layer_id, prev_layer_size, test_input):
            if convolutions and layer_id < len(conv_layers):
                if layer_id == len(conv_layers) - 1:
                    layer = nn.Sequential(
                        nn.Conv2d(prev_layer_size, conv_layers[layer_id], kernel_size=3),
                        nn.ReLU(),
                        nn.MaxPool2d(2, 2),
                        nn.Flatten(),
                    )
                    test_input = layer(test_input)
                    print("Conv output size:", test_input.shape[1])
                    return layer, test_input.shape[1], test_input

                else:
                    layer = nn.Sequential(
                        nn.Conv2d(prev_layer_size, conv_layers[layer_id], kernel_size=3),
                        nn.ReLU(),
                        nn.MaxPool2d(2, 2),
                    )
                    test_input = layer(test_input)
                    return layer, conv_layers[layer_id], test_input
            else:
                linear_layer_id = layer_id - len(conv_layers) if convolutions else layer_id
                next_layer_size = linear_layers[linear_layer_id]
                return (
                    nn.Sequential(
                        nn.Linear(prev_layer_size, linear_layers[linear_layer_id]),
                        nn.Tanh(),
                    ),
                    next_layer_size,
                    None,
                )

        next_layer_size = obs_space if isinstance(obs_space, int) else obs_space[-1]
        test_input = torch.zeros(obs_space)
        if self.gymnasium_obs_ordering:
            test_input = test_input.permute(0, 3, 1, 2)
        if shared_net:
            self.shared_net = nn.Sequential()
            for layer_id in range(shared_net_depth):
                layer, next_layer_size, test_input = get_next_layer(layer_id, next_layer_size, test_input)
                self.shared_net.add_module(f"shared_layer_{layer_id}", layer)
            layer_id += 1

        else:
            self.shared_net = nn.Identity()
            layer_id = 0

        self.critic = nn.Sequential()
        self.actor_mean = nn.Sequential()
        for i in range(
            layer_id,
            len(linear_layers) + len(conv_layers) if convolutions else len(linear_layers),
        ):
            layer, _, _ = get_next_layer(i, next_layer_size, test_input)  # create two different layers
            self.critic.add_module(f"critic_layer_{i}", layer)
            layer, next_layer_size, test_input = get_next_layer(i, next_layer_size, test_input)
            self.actor_mean.add_module(f"actor_layer_{i}", layer)

        self.critic.add_module("critic_output_layer", nn.Linear(linear_layers[-1], 1))
        self.actor_mean.add_module("actor_output_layer", nn.Linear(linear_layers[-1], action_space))
        self.actor_logstd = nn.Parameter(torch.zeros(1, action_space))

    def get_value(self, x):
        if self.gymnasium_obs_ordering:
            x = x.permute(0, 3, 1, 2)
        x = self.shared_net(x)
        return self.critic(x)

    def get_action_and_value(self, x, action=None, deterministic=False):
        if self.gymnasium_obs_ordering:
            x = x.permute(0, 3, 1, 2)
        x = self.shared_net(x)
        action_mean = self.actor_mean(x)
        action_logstd = self.actor_logstd.expand_as(action_mean)
        action_std = torch.exp(action_logstd)
        probs = Normal(action_mean, action_std)
        if action is None:  # if an action was passed, return the logprob, prob and value of that action
            if deterministic:
                action = action_mean
            else:
                action = probs.sample()
        return (
            action,
            probs.log_prob(action).sum(1),
            probs.entropy().sum(1),
            self.critic(x),
        )

    def copy(self):
        # Create a copy of the agent
        agent = Agent(**self.params)
        agent.load_state_dict(self.state_dict())
        return agent

    def save(self, filepath):
        torch.save(self.state_dict(), filepath)

    def load(self, filepath):
        self.load_state_dict(torch.load(filepath))
