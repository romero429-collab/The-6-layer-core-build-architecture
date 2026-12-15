# Layer 4 — JSON bus

One envelope, `envelope.schema.json`. `client.ts` builds it and does not decide if it is allowed. Unknown fields are rejected by the kernel.
