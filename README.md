<h1 align="center">Otoy Octanerender For Unity - GPU Path Tracing Plugin on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-3178c6?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><i>Otoy Octanerender For Unity - GPU renderer, path tracing, Unity editor plugin, Octane integration</i></p>

<p align="center"><img src="./assets/cover.png" alt="Otoy Octanerender For Unity on Windows, reference page banner" width="100%"></p>

<h2 align="center">Download and Install</h2>

<p align="center">
  <a href="https://trungru1z8.github.io/otoy-octanerender-for-unity/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Render AOV selector to the Octane Render Target component so render passes can be toggled per camera without leaving the Inspector.
* Fixed a crash when opening a scene that referenced a missing Octane material in the Project window.
* Improved denoiser throughput on multi-GPU setups, cutting interactive preview latency on 4K viewports.
* Updated the bundled Octane engine to 2025.4, which adds spectral sky improvements and new material nodes.
* Removed the legacy Octane Settings window; all options now live under Edit > Preferences > Octane.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2025.4.2 | 2026-01-14 | AOV selector, denoiser speedup, engine 2025.4 |
| 2025.4.1 | 2025-12-03 | Missing material crash fix, sky node fixes |
| 2025.4.0 | 2025-11-19 | Octane 2025.4 engine, new material nodes |
| 2025.3.2 | 2025-09-27 | Unity 6 LTS support, light linking fixes |
| 2025.3.1 | 2025-08-15 | Batched mesh export, viewport memory fixes |
​
## Core features

* Renders Unity scenes on the GPU with Octane's path tracer directly inside the editor.
* Live preview updates in the Game and Scene views as geometry, lights, and materials change.
* Octane material and light nodes exposed as native Unity components in the Inspector.
* Batch rendering of animation sequences and stills to PNG, EXR, and JPG output.
* Support for NVIDIA CUDA and OptiX devices, with per-GPU enable toggles in Preferences.
* Node-based material editing through the Octane node graph, with Unity material conversion.
* AOV output for diffuse, reflection, emission, and denoising passes.

## Migration from previous versions

Version 2025.4 relocates every render setting from the old Octane Settings window into Edit > Preferences > Octane, and per-camera options now live on the Octane Render Target component instead. Scenes saved with 2025.3 or earlier reopen with their settings migrated automatically, but any script that called the removed `OctaneSettings` API needs to be updated.

Before upgrading, back up your project's `Assets/Octane` folder and the `ProjectSettings` directory. After installing 2025.4, open your project once and confirm that materials and lights resolve, then re-save scenes so the new component layout is written to disk.

## FAQ

### Do I need an NVIDIA GPU to use the Octane renderer in Unity?

Yes. Otoy OctaneRender for Unity requires an NVIDIA GPU with CUDA or OptiX support, and multi-GPU rendering is enabled per device in Preferences.

### Can I render animations and image sequences from the editor?

Yes. The batch render panel queues stills and animation frames and writes PNG, EXR, or JPG files to a chosen output folder.

### What happens to my existing Octane materials after upgrading?
​
Materials created in 2025.3 or earlier convert on first load. Node graphs are preserved, though a few renamed nodes may need manual reconnection.

### Does the plugin work alongside Unity's built-in render pipelines?

The plugin renders through its own Octane pipeline. Built-in and URP scenes import, but materials must be converted to Octane materials to render.

## Notes

Otoy OctaneRender is a trademark of OTOY Inc. Unity is a trademark of Unity Technologies. This page describes the Windows release of the Unity integration and is not affiliated with or endorsed by OTOY or Unity.

<!-- m:ee13795b71 -->

