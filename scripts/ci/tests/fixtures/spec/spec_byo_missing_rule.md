# Fixture spec — one BYO service row without its resolution or refusal rule

<!-- byo-surface:start -->
- service: `inference` | state: live-registered | tenant_url: `https://api.nonagentic.ai/inference-router` | consumer: `produce.script` | resolution: tenant row → env → `unconfigured` | refusal: typed `unconfigured` naming `inference`
- service: `tts` | state: live-registered | tenant_url: `https://api.nonagentic.ai/tts/` | consumer: `produce.speech` | live: tenant probe reachable 200
- service: `asr` | state: live-registered | tenant_url: `https://api.nonagentic.ai/asr/` | consumer: `media.transcribe` | resolution: tenant row → env → `unconfigured` | refusal: typed `unconfigured` naming `asr`
- service: `image_gen` | state: live-registered | tenant_url: `https://api.nonagentic.ai/image-gen/` | consumer: `media.generate_image` | resolution: tenant row → env → `unconfigured` | refusal: typed `unconfigured` naming `image_gen`
- service: `vlm` | state: live-registered | tenant_url: `https://api.nonagentic.ai/vlm/` | consumer: `analyse.vision` (#2484, U8) | resolution: tenant row → env → `unconfigured` | refusal: typed `503 action-service-unconfigured` naming `vlm`
- service: `ocr` | state: live-registered | tenant_url: `https://api.nonagentic.ai/ocr/` | consumer: `analyse.ocr` (#2484, U8) | resolution: tenant row → env → `unconfigured` | refusal: typed `503 action-service-unconfigured` naming `ocr`
- service: `laya` | state: live-registered | tenant_url: `https://api.nonagentic.ai/laya/` | consumer: `laya.classify` | resolution: tenant row → env → `unconfigured` | refusal: typed `unconfigured` naming `laya`
- service: `video_gen` | state: unconfigured — NOT-RUN | tenant_url: none | consumer: `media.generate_video` | resolution: tenant row → env → `unconfigured` | refusal: typed `unconfigured` naming `video_gen`
<!-- byo-surface:end -->
