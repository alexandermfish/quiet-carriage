# Superseded Rust notepad proof

Before the scene-first correction, a native notepad-only prototype compiled and rendered on Linux. Its debug binary SHA-256 was `b203ce21575fa6de511dcb5d8df2a2fc7aafcd1bfcf5e44e2c9fe598f9def907`; screenshot SHA-256 was `193c2b0f8f2ccb34f17334c8529821c2b4fe38ec3b6ecaa2b0d00a01c456068e`. Formatting, Clippy and Windows cross-checking passed. It had zero application tests, with real editing/user evaluation unperformed.

The user correctly identified this as too narrow: the train view should come first, and the notes should be simple tasks within the same base scene. The current implementation replaces the editor and sidebar with that composition. These old checks do not validate it. See [current results](../../RESULTS.md).
