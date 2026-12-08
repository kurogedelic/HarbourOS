# Common system configuration

The package list is deliberately minimal. Add runtime dependencies after checking the actual HarbourShell build.

HarbourShell should be installed as a separately versioned component. The final system should launch it directly through systemd under an unprivileged account with only required device permissions. Display backend, executable path, session setup and recovery behavior must be verified before enabling a service.

Keep the panel/action registry and existing Rust runtime independent of the image builder. Avoid Raspberry Pi-specific assumptions in common userspace. No desktop environment or stock launcher is required by default.
