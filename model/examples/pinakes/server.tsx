// Keep the previous launch command working for the standalone Type System.
if (process.env.PINAKES_PORT) process.env.TYPE_SYSTEM_PORT ??= process.env.PINAKES_PORT;
await import('../type-system/server');
export {};
