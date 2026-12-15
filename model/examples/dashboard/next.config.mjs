/** @type {import('next').NextConfig} */
const nextConfig = {
  reactStrictMode: true,
  // Keep dev startup from writing a second AGENTS.md inside the workspace.
  agentRules: false,
  // Workspace TypeScript sources use ESM .js specifiers in @organon/task.
  experimental: { agentUpgrade: false, extensionAlias: { ".js": [".js", ".ts"] } },
};

export default nextConfig;
