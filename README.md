# Harbour OS

Harbour OS is a panel-based personal information environment designed for humans and agents.


It runs on top of Linux and focuses on journals, projects, devices, and long-lived knowledge rather than applications, files, and windows.


Harbour is inspired by ideas explored by Mobile Gear, Canon CAT, Newton, General Magic, Magic Cap, Knowledge Navigator, Psion, and Pomera.


The project asks a simple question:


> What would personal computing look like if it evolved around knowledge, projects, and agents instead of notifications, apps, and social feeds?


---


# What Harbour Is


Harbour is:


- a panel-oriented environment
- an action-oriented architecture
- an agent-friendly runtime
- a personal logbook and project console
- a lightweight environment for Linux systems


Harbour is not:


- a desktop environment
- a window manager
- a cyberdeck launcher
- a Linux distribution
- a chatbot frontend
- a replacement for the Linux kernel


Linux remains responsible for:


- hardware drivers
- networking
- storage
- audio
- process management


Harbour focuses on information, interaction, and organization.


---


# Core Principles


## Panels for Humans


Humans interact through panels.


Panels are persistent information surfaces.


Examples:


```txt
Today
Projects
Journal
Devices
Clock
Agent
MIDI
```


Panels may be:


- focused
- reordered
- minimized


Panels do not overlap.


Harbour intentionally avoids the desktop and window metaphor.


---


## Actions for Agents


All functionality is exposed through actions.


Examples:


```txt
journal.append
journal.search


project.list
project.status


device.status


timer.start
timer.stop
```


Actions are the stable interface of the system.


Humans, scripts, external tools, and AI agents all use the same actions.


---


## One Registry


Harbour is built around a central registry.


Modules register:


- actions
- panels
- metadata


The shell renders panels.


Agents call actions.


The registry connects both worlds.


---


## Device Independent


Harbour is designed to run on multiple devices.


Examples:


- Raspberry Pi
- Raspberry Pi Zero
- Raspberry Pi 3A+
- Cardputer-class systems
- Desktop Linux
- Future Harbour hardware


Device-specific differences are handled through device profiles.


The information model remains the same.


---


## Agent Independent


Harbour does not depend on a specific AI provider.


Harbour may communicate with:


- Hermes Agent
- Claude-based agents
- OpenAI-based agents
- local models
- future systems


Agents are replaceable.


Actions remain.


The system is built around skills and capabilities rather than models.


---


# Architecture


```txt
Modules
    ↓
Action Registry
    ↓
Harbour Daemon
    ↓
Panel Registry
    ↓
Harbour Shell
```


The daemon provides:


- registration
- routing
- state management
- discovery


Modules provide functionality.


The shell provides presentation.


Agents provide reasoning.


No component owns the entire system.


---


# User Interface Philosophy


Harbour uses a restrained visual language.


Rules:


- bitmap fonts
- no anti-aliasing
- integer coordinates
- theme roles instead of raw RGB values
- panel-based navigation
- keyboard-first design
- touch support when appropriate
- rotary encoders supported where available


The goal is clarity and longevity rather than visual novelty.


---


# Information Model


Harbour is organized around information rather than applications.


Examples:


```txt
Journal
Projects
Notes
Devices
Tasks
Knowledge
Agent Conversations
```


The emphasis is on continuity.


Information should remain useful across years of use.


---


# Why Harbour Exists


Modern computing is dominated by:


- notifications
- applications
- feeds
- cloud silos


Harbour explores a different path.


A place where:


- journals accumulate
- projects evolve
- agents assist
- knowledge remains accessible


The goal is not to recreate the past.


The goal is to continue exploring futures that were imagined but never fully realized.


---


# Long-Term Direction


Future work may include:


- agent integration
- skill discovery
- MCP interoperability
- WASM modules
- external automation
- MIDI integration
- hardware integration
- dedicated Harbour consoles


These are implementation details.


The central idea remains unchanged:


```txt
Panels for Humans.
Actions for Agents.
One Registry Between Them.
```
