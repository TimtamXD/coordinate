import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

const serverAddress = "http://localhost:7420";

export default defineConfig({
  plugins: [react()],
  server: { proxy: { "/api": serverAddress, "/mcp": serverAddress, "/calendar": serverAddress } },
  test: {
    environment: "jsdom",
    globals: true,
    include: ["tests/unit/**/*.test.{ts,tsx}"],
    setupFiles: ["tests/unit/setup.ts"],
    pool: "threads",
  },
});
