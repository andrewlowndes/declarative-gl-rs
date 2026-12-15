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
All dependencies for example demos have been marked as optional since they vary between examples and some are large and difficult to setup in some environments (ffmpeg / freetype). The native demos reside in the `demo` directory, each example can then be ran from that directory:

| Demo | Command |
| --- | --- |
| Basic | `cargo run --example basic` |
| Audio | `cargo run --example audio --features cpal` |
| Conservative line | `cargo run --example conservative_line` |
| Cubemap | `cargo run --example cubemap` |
| Cubemap2 | `cargo run --example cubemap2` |
| Egui | `cargo run --example egui` |
| Font | `cargo run --example font --features freetype` |
| Font2 | `cargo run --example font2 --features freetype` |
| Framebuffer | `cargo run --example framebuffer` |
| Geometry | `cargo run --example geometry` |
| Keyboard | `cargo run --example keyboard` |
| Multiple render targets | `cargo run --example multiple_render_targets` |
| Stencil test | `cargo run --example stencil_test` |
| SVG | `cargo run --example svg --features usvg` |
| Texture | `cargo run --example texture` |
| Texture cubemap | `cargo run --example texture_cubemap` |
| Texture video | `cargo run --example texture_video --features ffmpeg` |
| Texture volume | `cargo run --example texture_volume` |

Note: some demos use shaders and resources that have their own licences and should only be used in accordance with each individual licence.

### WASM demo

A WebAssembly demos is also available in the `demo_wasm` directory. Install prerequisites first via `rustup target add wasm32-unknown-unknown & cargo install trunk` and then run via `trunk serve`.

## Q/A
- Can we use `drop` to auto dispose resources?
The library provides methods for manual disposal of resources, this is because gpu resource usage is managed separately and graphics is usually limited to the main thread. For safety you should dispose of resources when they are guaranteed not to be still in use on the gpu (scene change for example).

- Is `unsafe` used in this library?
Yes all initialisations around creating gpu resources are considered unsafe operations.
