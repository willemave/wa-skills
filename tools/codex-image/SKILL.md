---
name: codex-image
description: Generate or edit raster images (photos, illustrations, icons, textures, hero art) with the codex-image CLI on the ChatGPT subscription.
---

# Image generation

Use `codex-image` to generate or edit raster images (photos, illustrations, icons, textures, hero art). It runs the Codex CLI's image tool on the ChatGPT subscription and removes API keys from Codex's environment. Each image uses subscription quota and takes about 1 minute, so keep `-n` small. The CLI stops a run after 15 minutes.

```sh
codex-image "Watercolor lighthouse on a rocky coast at dawn, soft pastel palette" -a landscape -o art/hero.png
codex-image "Flat app icon of a red teapot, white background, centered" -n 3 -o icons/teapot.png
codex-image "Make the teapot blue; keep everything else" -i icons/teapot-1.png -o icons/teapot-blue.png
```

It prints `{"thread_id", "files"}`. Look at every file before you use it. Use SVG or code for vector art and icon systems.
