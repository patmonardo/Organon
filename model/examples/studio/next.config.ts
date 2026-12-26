import type { NextConfig } from 'next';

export default {
  async redirects() {
    return [{ source: '/supplier-dashboard', destination: '/suppliers/dashboard', permanent: false }];
  },
  reactStrictMode: true,
  devIndicators: { position: 'bottom-left' },
  agentRules: false,
  experimental: { agentUpgrade: false },
} satisfies NextConfig;
