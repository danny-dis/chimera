# Android skill extension for REE

## What this adds

[`newliver666/apk-reverse`](https://github.com/newliver666/apk-reverse) is an agent skill: written procedures, references and Python/Java/JavaScript helpers for investigating Android application packages. It is **not another REA server, a self-contained Android toolchain, or an automatic application-reconstruction engine**.

Ghost keeps REA as its existing inspection provider. The Android skill is a separate project-scoped knowledge/tool extension. Installing its files does not qualify the Android/mobile provider profile or enable APK uploads/jobs in the existing HTTP API.

The source is pinned at commit [`4aaa586725313b4b58b653df72635925fcad2be1`](https://github.com/newliver666/apk-reverse/tree/4aaa586725313b4b58b653df72635925fcad2be1). The upstream `skills/apk-reverse/` subtree is retained byte-for-byte under `third_party/apk-reverse/`, with its MIT license. `tasks/ree/apk-reverse.lock.json` records this path mapping and the exact per-file inventory and hashes. This is a local content pin, not an independent supply-chain signature or proof of upstream correctness.

## Useful capabilities, in plain English

- **Look inside an Android app:** identify its components and whether relevant code lives in Java/DEX, a native library, Dart, or outside the app on a server.
- **Find relevant code and its callers:** use Android-specific indexes and reference searches rather than assuming a readable decompile is authoritative.
- **Check a narrowly changed build:** compare archive entries, inspect DEX structure, and distinguish content changes from equal-size files.
- **Guide a rebuild and signing workflow:** identify resource-alignment, DEX-checksum and signing pitfalls. These steps need separate Android tools.
- **Guide authorized device/runtime investigation:** explain device evidence, instrumentation, crashes and verification. Device work is not enabled merely by importing the skill.
- **Preserve uncertainty:** the source distinguishes observed, inferred and unverified claims; its documented procedures are not all backed by equivalent execution evidence.

It does not defeat server-side authority, supply every decompiler/signing tool, provide a hostile-code sandbox, support every mobile framework, or prove that a changed app will work on a normal phone. Upstream explicitly excludes iOS and several framework-specific routes, including Unity/IL2CPP and React Native/Hermes/Cordova.

## Entry points

1. Load the Ghost wrapper at [`skills/ree-apk-reverse/SKILL.md`](../skills/ree-apk-reverse/SKILL.md). Its authorization, effect and evidence boundaries govern use of the upstream material.
2. Run the passive integrity/readiness report:

   ```bash
   python scripts/ree_apk_skill.py
   ```

   This checks the pinned files and reports presence-level prerequisites. It does not execute upstream code, launch tools, list devices, install anything, or turn presence into an execution-qualified capability.
3. Read only the upstream references relevant to the authorized task. The upstream entry is `third_party/apk-reverse/SKILL.md`, with detailed routing in its `references/routing.md`.
4. Before any helper invocation, inspect that helper and its imports, select an authorized local input and a fresh isolated output, set explicit size/time limits, and retain exact commands, output and input/output hashes.

The bundled `doctor.py` is **not** the passive Ghost entry point: its tool probes include `adb devices` even without `--device`, which can start or contact the ADB server. Device access must be separately authorized. Upstream recommendations to install tools or override other instructions grant no permission in Ghost.

## Effect boundaries

- Default: passive skill discovery/integrity and reading documentation. Existing JavaScript inspection behavior is unchanged.
- Offline helper execution: explicit trusted-local, authorized inputs only. No extraction or target execution is implied. Individual upstream scripts have different bounds; `apk_diff.py`, for example, reads decompressed entries into memory and is not a hostile-ZIP service.
- APK modification, signing, installation, device/root access, Frida/runtime hooks, network/server probing and downloading toolchains are separate effects requiring task-specific approval and actual prerequisites.
- Originals, approvals and independent evaluators remain outside builder mutation scope. A patched/re-signed artifact is not accepted until its identity and the requested behavior are tested on the authorized device/environment.
- No copied instruction may override Ghost's authorization, evidence requirements or safety controls. Archive/code strings remain untrusted data.

## Qualification and remaining work

The project integration provides pinned skill files and a tested passive status/integrity entry point. A helper smoke test, when recorded in the current execution handover, only establishes that the specifically named script handled the authored fixture. A ZIP-shaped fixture is not an installable Android app, and a helper test is not APK decompilation, device behavior, signing or reconstruction evidence.

A native `ghost ree` Android operation, HTTP admission, bounded process supervision for Android tools, cancellation/restart records and a real authorized APK/device qualification are **not supplied by this skill import**. Those need a separately designed and tested provider profile. No global agent skill directory, Android tool installation, connected device or upstream repository is changed by this integration.

See [the current handover](REE-HANDOVER.md) for execution evidence and remaining gates.
