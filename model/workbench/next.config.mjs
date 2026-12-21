/** @type {import('next').NextConfig} */
const nextConfig = {
  reactStrictMode: true,
  // Keep dev startup from writing a second AGENTS.md inside the workspace.
  agentRules: false,
  experimental: { agentUpgrade: false },
};

export default nextConfig;
