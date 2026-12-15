# Layer 6 — adapters

`typescript/peripherals.ts` builds `peripheral.open`. It does not open a camera. The adapter touches the OS only after the kernel returns `ok`.
