import { resolve } from "node:path";
import { defineConfig } from "vitest/config";

export default defineConfig({
  resolve: {
    // Share the app router with renderers imported from model/src/graphics.
    dedupe: ["next", "react", "react-dom"],
    alias: {
      "@sdk": resolve("../src"),
      "@organon/model/sdsl": resolve("../src/sdsl"),
      "@": resolve("app"),
      "@data": resolve("app/data"),
      "@model": resolve("app/model"),
      "@graphics": resolve("app/graphics"),
      "@controller": resolve("app/controller"),
      "@view": resolve("app/view"),
    },
  },
  test: {
    include: ["app/**/*.{spec,test}.{ts,tsx}"],
  },
});
