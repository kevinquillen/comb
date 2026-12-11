# ADR 0040: Terminal parameter ownership and constructor I/O

Status: Accepted

## Context

Pinned Config::setCommandLineValues walks argv in order. A reached runtime-set
consumes its next two tokens even if they look like short flags, terminal commands,
stdin requests or unsupported options. Config set/delete likewise own their
parameters, and then terminate. Short switches run in byte order, ignoring embedded
dashes. The first error or terminal action prevents subsequent mutation. Config's
constructor discovers XML and probes stdin only after argument processing returns.

This slice audits those existing boundaries in actual PHPCS and PHPCBF command
processes. It does not add a new parser or change runtime behavior. The unchanged
pinned Config implementation is the oracle; upstream fixtures remain untouched.

## Verification

Thirteen transactions extend fixtures/config-commands/cases.json. They cover
flag-like and empty runtime parameters, consumed stdin/unknown tokens, later real
terminal actions, errors before runtime assignments, missing runtime arguments,
config keys spelled like version/help switches, embedded short-cluster dashes and
early exits before writes. Both modes compare separate stdout/stderr, exit status
and exact persistent bytes in disposable installations. Existing suite isolation,
source-copy checks and path preflight remain intact.

A native process regression additionally keeps a stdin pipe open while requesting
version after runtime assignments and an explicit stdin marker. Malformed project
XML is present and PHP is absent from PATH. Both binaries must terminate with the
exact version output, no stderr, no configuration file and unchanged XML. A five
second watchdog kills and reaps a stalled child so a regression cannot hang CI.
This establishes early exit, not interactive or delayed-input capture parity.

## Consequences

Parameter ownership and constructor avoidance have additional focused evidence;
no runtime correction was necessary. CLI features remain partial, PHP INI remains
an explicit approved limitation, and M1 is not complete. Live oracle evidence is
Linux with closed stdin and C locale. Portable native tests run in the existing
Linux/macOS/Windows CI matrix; local Linux results do not establish that the other
platform jobs have passed or live PHP equivalence on those systems.

The remaining audit concerns XML/runtime/environment errors and platform-specific
constructor behavior. Registry binding, analysis, interactive checking, explanation,
filter execution and report generation still depend on later milestones. Nothing
in these terminal tests authorizes PHP execution or silent fallback.
