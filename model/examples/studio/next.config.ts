import type { NextConfig } from 'next';

export default {
  reactStrictMode: true,
  devIndicators: { position: 'bottom-left' },
  agentRules: false,
  experimental: { agentUpgrade: false },
} satisfies NextConfig;
