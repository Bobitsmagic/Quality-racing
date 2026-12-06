import numpy as np
np.random.seed(0)
import socket

import matplotlib.pyplot as plt

IP = '127.0.0.1'

OK_BYTE = 42

class FloatObservation():

    def __init__(self, num_envs=16, buffer_size=3, obs_kwargs={}):
        self.num_envs = num_envs
        self.buffer_size = buffer_size
        self.obs_kwargs = obs_kwargs

        self.obs_space = 32

        self.obs_array = np.zeros((self.num_envs, self.obs_space))

        self.obs_array = np.zeros((self.num_envs, self.obs_space))
        self.buffered_obs = np.zeros((self.num_envs, self.buffer_size * self.obs_space))

    def receive_obs(self, socket, env_id, roll_buffer=True, render=False):
        dt = np.dtype(np.float64)
        dt = dt.newbyteorder('>')
        new_obs = np.frombuffer(socket.recv(self.obs_space*8), dtype=dt)
        self.obs_array[env_id] = new_obs / 100
        
        if roll_buffer:
            self.buffered_obs[env_id, :-self.obs_space] = self.buffered_obs[env_id, self.obs_space:]
        self.buffered_obs[env_id, -self.obs_space:] = self.obs_array[env_id]


class QualityRacingEnv():

    def __init__(self, base_port=34254, num_envs=16, render_mode=None, action_frames=1, agent_index=0, buffer_frames=1, no_progress_steps_before_termination=256, obs_kwargs={}):

        self.action_space = (num_envs, 3)
        
        self.num_envs = num_envs

        self.num_steps = np.zeros(self.num_envs)
        
        self.render_mode = render_mode

        self.action_frames = action_frames
        self.agent_index = agent_index
        self.buffer_frames = buffer_frames

        self.reward_index = 0 # to switch between different reward functions during training

        self.obs = FloatObservation(num_envs=self.num_envs, buffer_size=self.buffer_frames, obs_kwargs=obs_kwargs)
        # self.buffered_obs = np.zeros((self.num_envs, self.buffer_frames * self.obs.obs_space))
        
        self.terminated = np.full(self.num_envs, False)
        self.truncated = np.full(self.num_envs, False)
        self.reset_next_step = np.full(self.num_envs, False)

        self.last_rewards = np.zeros((num_envs, no_progress_steps_before_termination))
        
        self.sockets = []
        for i in range(self.num_envs):
            sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            sock.connect((IP, base_port + i))
            self.sockets.append(sock)

            # [1 byte] Show game (42 false), (69 true)
            hello_byte = 69 if self.render_mode == "human" and i == 0 else 42
            self.sockets[i].send(hello_byte.to_bytes())

            self.obs.receive_obs(self.sockets[i], i, roll_buffer=True, render=self.render_mode=="human")
            self.obs.buffered_obs[i] = np.repeat(self.obs.obs_array[i], self.buffer_frames, axis=0)

    def step(self, actions):
        dt = np.dtype(np.float64)
        dt = dt.newbyteorder('>')
        actions = actions.astype(dt) # (num_envs, 3)

        rewards = np.zeros(self.num_envs)
        results = np.full(self.num_envs, -1)

        for i in range(1 if self.render_mode=="human" else self.num_envs):
            if self.reset_next_step[i]:
                self.reset(i, random_inputs_after_reset)

        for frame in range(self.action_frames): # execute action for action_frames steps
        
            for i in range(1 if self.render_mode=="human" else self.num_envs):
                if self.terminated[i] or self.truncated[i] or self.reset_next_step[i]:
                    continue
            
                # execute actions
                input_byte = 0
                self.sockets[i].send(input_byte.to_bytes())
                self.sockets[i].send(actions[i].tobytes())
                self.num_steps[i] += 1

            for i in range(1 if self.render_mode=="human" else self.num_envs):
                if self.terminated[i] or self.truncated[i] or self.reset_next_step[i]:
                    continue
                
                # result [1 byte]
                res = int.from_bytes(self.sockets[i].recv(1))

                results[i] = res

                self.truncated[i] = self.num_steps[i] >= 6000 # TODO: make it a parameter
                
                rewards[i] -= 0.1
                if res == 1: # crash / reset
                    rewards[i] -= 10
                    self.terminated[i] = True
                
                if res == 2:
                    rewards[i] += 10_000/571

                if res == 3 or res == 4:
                    print("Finished a lap", np.frombuffer(self.sockets[i].recv(8), dtype=np.float64))
                
                # observe
                self.obs.receive_obs(self.sockets[i], i, roll_buffer=frame==0, render=self.render_mode=="human")

        for i in range(1 if self.render_mode=="human" else self.num_envs):
            self.last_rewards[i,:-1] = self.last_rewards[i, 1:]
            self.last_rewards[i,-1] = rewards[i]
            if self.last_rewards[i].sum() < -0.1*(self.last_rewards.shape[-1]-1):
                self.terminated[i] = True
                rewards[i] -= 10
        self.reset_next_step = np.logical_or(self.terminated, self.truncated)

        return self.obs.buffered_obs, rewards, self.terminated, self.truncated, {"res":results}

    
    def reset(self, env_id=0, seed=None):

        reset_byte = 1
        self.sockets[env_id].send(reset_byte.to_bytes()) # reset lap
        
        # observe
        self.obs.receive_obs(self.sockets[env_id], env_id, render=self.render_mode=="human")

        self.obs.buffered_obs[env_id] = np.repeat(self.obs.obs_array[env_id], self.buffer_frames, axis=0)

        self.truncated[env_id] = False
        self.terminated[env_id] = False
        self.num_steps[env_id] = 0
        self.last_rewards[env_id] = np.zeros(self.last_rewards.shape[-1])

        return self.obs.buffered_obs[env_id], {}
    
    def close(self):
        for sock in self.sockets:
            sock.close()