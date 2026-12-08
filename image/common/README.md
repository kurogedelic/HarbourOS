# Common userspace

HarbourShell is imported as its upstream deb, including assets and license notices. Do not run its stock-system installer against the build host. HarbourOS overrides the user service's stock launcher fallback without editing the imported package.

The initial system preset is intentionally small. Validate static dependencies and user-session services during board bring-up. A first-boot setup must create UID 1000, configure required device permissions, enable linger and enable the shell user unit before automatic shell startup is supported.
