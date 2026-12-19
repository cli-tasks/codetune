import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

export default defineConfig({
  plugins: [react(), tailwindcss()],
  build: {
    rolldownOptions: {
      output: {
        codeSplitting: {
          groups: [
            {
              name: "react",
              test: /node_modules[\\/](react|react-dom|scheduler)[\\/]/,
              priority: 30,
            },
            {
              name: "editor-lang",
              test: /node_modules[\\/](@codemirror[\\/]lang-|@lezer[\\/](python|rust|javascript|cpp|css|html|markdown))[\\/]/,
              priority: 25,
            },
            {
              name: "editor",
              test: /node_modules[\\/](@codemirror|@lezer|@uiw|crelt|style-mod|w3c-keyname)[\\/]/,
              priority: 20,
            },
            {
              name: "audio",
              test: /node_modules[\\/](wavesurfer\.js|@wavesurfer)[\\/]/,
              priority: 20,
            },
            {
              name: "ui",
              test: /node_modules[\\/](@radix-ui|lucide-react|motion|framer-motion|sonner|clsx|tailwind-merge)[\\/]/,
              priority: 10,
            },
            {
              name: "vendor",
              test: /node_modules[\\/]/,
              priority: 0,
            },
          ],
        },
      },
    },
  },
  server: {
    port: 5173,
    proxy: {
      "/api": "http://127.0.0.1:8787",
    },
  },
});
