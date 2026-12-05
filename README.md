# embree4-rs

High-level wrapper for
[Intel's Embree](https://www.embree.org/)
4 high-performance ray tracing library.

Bindings from
[embree4-sys](https://crates.io/crates/embree4-sys)
are used.

A valid Embree installation is required. See
[Installation of Embree](https://github.com/RenderKit/embree#installation-of-embree)
from the Embree docs.

Bindings track Embree 4.5.0 with upstream default build options (instance
arrays are enabled by default since 4.3). `RTCHit` and related structs depend
on those options, so the installed runtime must be built the same way; an
Embree 4.2 runtime is not compatible.
