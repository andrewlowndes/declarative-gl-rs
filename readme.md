# Declarative GL
Manage the OpenGL state machine cleanly via intermediate structures that wrap and mirror the graphics structures. This library uses Rust and wraps the low-level <a href="https://github.com/grovesNL/glow" title="Click here to view the glow library">glow</a> library to call OpenGL/WebGL functions.

## Intermediate structures
The graphics primitives are managed in wrapped structures that map naturally to the underlying graphics state.

| Name | Responsibility |
| --- | --- |
| Bindings | Container for the data sent to a draw call, contains the samplers, attributes and transform feedback |
| Buffer | Handles copying and binding array buffers |
| Framebuffer | Handles render targets including blitting, copying to texture, reading to buffer |
| Sampler | Re-usable sampling info for sampling textures |
| Shader | Handles compiling, linking and uniform/attribute info |
| Texture | Loads textures, allows copying to a buffer or array |
| TransformFeedback | Container for the gl transform feedback instance |
| VertexArray | Container for the gl vertex array instance |

Note the structures used are NOT designed to be generalised over multiple graphics APIs such as re-using parts of WebGPU APIs - this is because OpenGL has different features from modern APIs such as transform feedback and lack of compute shaders.

## Example demos
All dependencies for example demos have been marked as optional since they vary between examples and some are large and difficult to setup in some environments (ffmpeg / freetype).

| Demo | Command |
| --- | --- |
| Basic | `cargo run --example basic --features egui` |
| Audio | `cargo run --example audio --features egui,cpal` |
| Conservative line | `cargo run --example conservative_line --features egui` |
| Cubemap | `cargo run --example cubemap --features egui` |
| Cubemap2 | `cargo run --example cubemap --features egui` |
| Egui | `cargo run --example egui --features egui` |
| Font | `cargo run --example font --features egui,freetype` |
| Font2 | `cargo run --example font2 --features egui,freetype` |
| Framebuffer | `cargo run --example framebuffer --features egui,image` |
| Geometry | `cargo run --example geometry --features egui` |
| Keyboard | `cargo run --example keyboard --features egui,image` |
| Multiple render targets | `cargo run --example multiple_render_targets --features egui,image` |
| Stencil test | `cargo run --example stencil_test --features egui ` |
| SVG | `cargo run --example svg --features egui,usvg` |
| Texture | `cargo run --example texture --features egui,image` |
| Texture cubemap | `cargo run --example texture_cubemap --features egui,image` |
| Texture video | `cargo run --example texture_video --features egui,ffmpeg` |
| Texture volume | `cargo run --example texture_volume --features egui,image` |
| WASM | Install via `rustup target add wasm32-unknown-unknown & cargo install trunk`, run via `cd examples/wasm & trunk serve` |

Note: some demos use shaders and resources that have their own licences and should only be used in accordance with each individual licence.

## Q/A
- Can we use `drop` to auto dispose resources?
The library provides methods for manual disposal of resources, this is because gpu resource usage is managed separately and graphics is usually limited to the main thread. For safety you should dispose of resources when they are guaranteed not to be still in use on the gpu (scene change for example).

- Is `unsafe` used in this library?
Yes all initialisations around creating gpu resources are considered unsafe operations.
