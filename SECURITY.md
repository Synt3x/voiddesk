# Security policy

VoidDesk is remote-control software, so security bugs matter. It is a personal,
vibe-coded project (written largely by AI under the maintainer's review) and has
not been independently audited.

## Reporting a vulnerability

Please **do not open a public issue**. Use GitHub's private vulnerability
reporting instead: go to the repository's **Security** tab and choose
**Report a vulnerability**.

Include what you found, how to reproduce it, and what an attacker could do with it.
There is no bug bounty.

## Scope

In scope: the relay, host, client, protocol (`crates/proto`), installer and the
update path (release manifests and signatures).

The threat model and design are described in [docs/security.md](docs/security.md).
