# Walk-game look assets

Every source below is CC0 or OFL. Converted bytes are committed; `scripts/walk-game/look-assets.py`
fetches, verifies and regenerates them.

## look/sky/sky.walkcube

- Source: https://ambientcg.com/get?file=IndoorEnvironmentHDRI003_1K.zip
- Licence: CC0-1.0 (ambientCG (Indoor Environment HDRI 003))
- Adaptation: IndoorEnvironmentHDRI003 adapted to the game's sun direction; GGX-prefiltered specular + cosine diffuse RGBA16F cubes
- Source sha256: `a0a7401734ecb8dcdcffb1eeae29bcdc1a631ee953f51e6f77f91e2ae2b136a5`
- Output sha256: `b8e116f59706c9b33f31812e6927bcf1c11c717744166b29751596a172f0da02` (274444 bytes)

## look/textures/terrazzo_albedo.jpg

- Source: https://ambientcg.com/get?file=Terrazzo001_1K-JPG.zip
- Licence: CC0-1.0 (ambientCG (Terrazzo 001))
- Adaptation: 512 px, sRGB
- Source sha256: `461e2867399393c1d49334202c931627867e83d7df9ec144dc62d430f10d3bee`
- Output sha256: `5b43c81a5724bfd6668de7070606e2fcbf287bf75a59fb935eae6d809abdc655` (115613 bytes)

## look/textures/terrazzo_normal.jpg

- Source: https://ambientcg.com/get?file=Terrazzo001_1K-JPG.zip
- Licence: CC0-1.0 (ambientCG (Terrazzo 001))
- Adaptation: 512 px, OpenGL +Y normal
- Source sha256: `461e2867399393c1d49334202c931627867e83d7df9ec144dc62d430f10d3bee`
- Output sha256: `2c2cf8d733d2b82acb4f940307255b12eab2c83339ce2aa6aff855e9688be59d` (31020 bytes)

## look/textures/terrazzo_mr.jpg

- Source: https://ambientcg.com/get?file=Terrazzo001_1K-JPG.zip
- Licence: CC0-1.0 (ambientCG (Terrazzo 001))
- Adaptation: 512 px, roughness in G, metallic 0 in B
- Source sha256: `461e2867399393c1d49334202c931627867e83d7df9ec144dc62d430f10d3bee`
- Output sha256: `c4c65902af9e649f1b0d10c79c47989531515e097f4546effad66f773d95cf91` (39505 bytes)

## look/textures/plaster_albedo.jpg

- Source: https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/grey_plaster/grey_plaster_diff_1k.jpg
- Licence: CC0-1.0 (Poly Haven (grey_plaster))
- Adaptation: 512 px, sRGB
- Source sha256: `dcf34c5f3801cc43189f0edae3c430b602c827956e9d6ce4b89a85e53e952da9`
- Output sha256: `6c62d334e9531cd438ec0e18d7ec6a628f6cd24a0d8272bfbb1e76eb7a4d7715` (86777 bytes)

## look/textures/plaster_normal.jpg

- Source: https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/grey_plaster/grey_plaster_nor_gl_1k.jpg
- Licence: CC0-1.0 (Poly Haven (grey_plaster))
- Adaptation: 512 px, OpenGL +Y normal
- Source sha256: `85fe18209cb354b582003892898ee0cd6fe6b853644e01983718fc011140c0c2`
- Output sha256: `479e5575af2fa5b2eacd3dcec7b70236054b02aba8312a291e3025a3280c34a3` (29916 bytes)

## look/textures/plaster_mr.jpg

- Source: https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/grey_plaster/grey_plaster_rough_1k.jpg
- Licence: CC0-1.0 (Poly Haven (grey_plaster))
- Adaptation: 512 px, roughness in G, metallic 0 in B
- Source sha256: `67566b1b5ee25502596916303c246b08d47725b8a697283cfdc1494e6f659aa2`
- Output sha256: `7edf0815e08281a06fb87376787fdc831cd2df375c68c37a68b3a38aa2fe11ea` (91170 bytes)

## look/textures/wood_albedo.jpg

- Source: https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/wooden_floor_02/wooden_floor_02_diff_1k.jpg
- Licence: CC0-1.0 (Poly Haven (wooden_floor_02))
- Adaptation: 512 px, sRGB
- Source sha256: `82e56941b7554ad8069d3e5fffa149165b01f52bafa2f631f1618a6cf166fd88`
- Output sha256: `30dea83cd5f818e788f26adff4d2eaaedfdd32e0bd2cd54b6ce7621bbc03c791` (60870 bytes)

## look/textures/wood_normal.jpg

- Source: https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/wooden_floor_02/wooden_floor_02_nor_gl_1k.jpg
- Licence: CC0-1.0 (Poly Haven (wooden_floor_02))
- Adaptation: 512 px, OpenGL +Y normal
- Source sha256: `4ed9a5ddf84c7362642f1d866d838c746621448c421a9a85f58b4debc14e8ba1`
- Output sha256: `f2a799c2bdc7e32df475926d4a6d131700e2527c2e9db9d8bd3bab18764d1ccb` (10856 bytes)

## look/textures/wood_mr.jpg

- Source: https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/wooden_floor_02/wooden_floor_02_rough_1k.jpg
- Licence: CC0-1.0 (Poly Haven (wooden_floor_02))
- Adaptation: 512 px, roughness in G, metallic 0 in B
- Source sha256: `6226c1fc88ace4d7aa8d8d11bc87b66dbc693fb51134709ee560bd0c71bd40eb`
- Output sha256: `699236d50127cc8d5630f938bdc1ca72c62c4570d02be41fa315460bf6574d15` (27692 bytes)

## look/ui/wordmark.jpg

- Source: https://raw.githubusercontent.com/google/fonts/main/ofl/dmserifdisplay/DMSerifDisplay-Regular.ttf
- Licence: OFL-1.1 (Google Fonts (DM Serif Display, Colophon Foundry))
- Adaptation: neon wordmark generated from DM Serif Display
- Source sha256: `8cc3643535edf039aa5d95440a8542735e9197e4f4b8d9303e980fefbf5ab616`
- Output sha256: `c867686fceffe06fbe059f2c151009b74bb9cb549206b8e4c41f6c2964dca5a6` (10036 bytes)

## look/backdrop/skyline.jpg

- Source: https://dl.polyhaven.org/file/ph-assets/HDRIs/hdr/1k/venice_sunset_1k.hdr
- Licence: CC0-1.0 (Poly Haven (venice_sunset))
- Adaptation: 120x60 degree sunset window, ACES tonemapped and warm graded
- Source sha256: `92fe2b29b1957828fb8925a57633540bbba5bf380d9285ed553443e834249352`
- Output sha256: `2ce409db8b34890d294e69035f66c7be2b1901b72dd0c85039f32f36240cf874` (58779 bytes)

## look/ui/header.jpg

- Source: https://dl.polyhaven.org/file/ph-assets/HDRIs/hdr/1k/venice_sunset_1k.hdr
- Licence: CC0-1.0 (Poly Haven (venice_sunset))
- Adaptation: 512x128 crop of the backdrop for the platform panel
- Source sha256: `92fe2b29b1957828fb8925a57633540bbba5bf380d9285ed553443e834249352`
- Output sha256: `b23e7d5b7169c546bc7b203fa4b4bcb004750e01b0d53564d8f45d15a9e998bd` (16354 bytes)

## look/models/palm.glb

- Source: https://api.flockbay.com/bootstrap/library/models/v1/e508afe01bad4b18b3f8c9e4469207c170d90b6230529944a4ca6b09e866dc06/tree_palmDetailedTall.glb
- Licence: CC0-1.0 (Kenney (Nature Kit, tree_palmDetailedTall))
- Adaptation: copied verbatim
- Source sha256: `2cbea0f9621cde884c63a7b4ad787bda1d051fa27ef3c66b9f2b65328dc53683`
- Output sha256: `2cbea0f9621cde884c63a7b4ad787bda1d051fa27ef3c66b9f2b65328dc53683` (28204 bytes)

## look/fonts/Barlow-Regular.ttf

- Source: https://raw.githubusercontent.com/google/fonts/main/ofl/barlow/Barlow-Regular.ttf
- Licence: OFL-1.1 (Google Fonts (Barlow, Jeremy Tribby))
- Adaptation: Latin subset
- Source sha256: `95aa02c7c43096e0dd44d787ba6216864a67157e402adab59b35572e0c1577ea`
- Output sha256: `56985f65b758f9a4d0265891517a6f9b53e23cc482c4fbd9354e4497733015ba` (42948 bytes)

## look/fonts/BarlowCondensed-SemiBold.ttf

- Source: https://raw.githubusercontent.com/google/fonts/main/ofl/barlowcondensed/BarlowCondensed-SemiBold.ttf
- Licence: OFL-1.1 (Google Fonts (Barlow Condensed, Jeremy Tribby))
- Adaptation: Latin subset
- Source sha256: `7b619d14bc2327509a9ef32b0890f709626f7ecc9ff61191c2a4314c5499d2d9`
- Output sha256: `b65286b204b24db87c0d1af65ce4be624e9a2292aa88495de455a9605bbde2c4` (45768 bytes)

## look/fonts/DMSerifDisplay-Regular.ttf

- Source: https://raw.githubusercontent.com/google/fonts/main/ofl/dmserifdisplay/DMSerifDisplay-Regular.ttf
- Licence: OFL-1.1 (Google Fonts (DM Serif Display, Colophon Foundry))
- Adaptation: Latin subset
- Source sha256: `8cc3643535edf039aa5d95440a8542735e9197e4f4b8d9303e980fefbf5ab616`
- Output sha256: `51b8e9cfaa183741c0d74c351c338ae29800a419dc6f18a0cff7f9c4663562e5` (51420 bytes)

## look/fonts/OFL.txt

- Source: https://raw.githubusercontent.com/google/fonts/main/ofl/barlow/OFL.txt
- Licence: OFL-1.1 (SIL Open Font License 1.1)
- Adaptation: OFL 1.1 text (Barlow and Barlow Condensed)
- Source sha256: `186d750eb496a4c17a76385f82be6aea2ac1cf2de074a811d63786cf374ea73f`
- Output sha256: `186d750eb496a4c17a76385f82be6aea2ac1cf2de074a811d63786cf374ea73f` (4377 bytes)

## look/fonts/OFL-DMSerifDisplay.txt

- Source: https://raw.githubusercontent.com/google/fonts/main/ofl/dmserifdisplay/OFL.txt
- Licence: OFL-1.1 (SIL Open Font License 1.1)
- Adaptation: OFL 1.1 text (DM Serif Display)
- Source sha256: `a3e5cdd67d4571dd0a24fcc968de0efde7ae97ef752daf0906e4767619dd7231`
- Output sha256: `a3e5cdd67d4571dd0a24fcc968de0efde7ae97ef752daf0906e4767619dd7231` (4605 bytes)

