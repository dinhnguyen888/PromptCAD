# Bảng tra dependency của năm thư viện

Mỗi dòng là một cặp tên và phiên bản. Nhấn vào tên để mở manifest. Cột nền tảng ghi **W** cho Windows MSVC x64, **L** cho Linux x64, **WL** cho cả hai. Dấu – nghĩa là gói vắng mặt trong cấu hình đó. Gói trống cả bốn cột chỉ xuất hiện khi Cargo xét mọi nền tảng. Cột cuối minh họa một đường dẫn đến gói, có thể khác giữa các cấu hình.

Xem [phạm vi và cách đọc giấy phép](licensing.md) trước khi sử dụng. Bốn cột lần lượt ứng với mặc định, thêm tính năng tài liệu, thêm GPU và bật cả hai.

| Crate | Phiên bản | Giấy phép khai báo | Gốc | Tài liệu | GPU | Cả hai | Đường dẫn mẫu |
|---|---|---|---|---|---|---|---|
| [acadrust](https://github.com/hakanaktt/acadrust/blob/fda4db097d97e2bd9b8594abe3c977e14f0ff148/Cargo.toml) | 0.6.9 | MPL-2.0 | WL | WL | WL | WL | acadrust |
| [adler2](https://docs.rs/crate/adler2/2.0.1/source/Cargo.toml) | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → flate2 → miniz_oxide → adler2 |
| [ahash](https://docs.rs/crate/ahash/0.8.13/source/Cargo.toml) | 0.8.13 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → ahash |
| [aho-corasick](https://docs.rs/crate/aho-corasick/1.1.5/source/Cargo.toml) | 1.1.5 | Unlicense OR MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → regex → aho-corasick |
| [allocator-api2](https://docs.rs/crate/allocator-api2/0.2.21/source/Cargo.toml) | 0.2.21 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → fontdue → hashbrown → allocator-api2 |
| [android_system_properties](https://docs.rs/crate/android_system_properties/0.1.6/source/Cargo.toml) | 0.1.6 | MIT OR Apache-2.0 | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → android_system_properties |
| [anyhow](https://docs.rs/crate/anyhow/1.0.105/source/Cargo.toml) | 1.0.105 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → anyhow |
| [arrayvec](https://docs.rs/crate/arrayvec/0.7.8/source/Cargo.toml) | 0.7.8 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → arrayvec |
| [ash](https://docs.rs/crate/ash/0.38.0+1.3.281/source/Cargo.toml) | 0.38.0+1.3.281 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → ash |
| [autocfg](https://docs.rs/crate/autocfg/1.5.1/source/Cargo.toml) | 1.5.1 | Apache-2.0 OR MIT | WL | WL | WL | WL | acadrust → earcut → num-traits → autocfg |
| [base64](https://docs.rs/crate/base64/0.22.1/source/Cargo.toml) | 0.22.1 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → base64 |
| [bit-set](https://docs.rs/crate/bit-set/0.10.0/source/Cargo.toml) | 0.10.0 | Apache-2.0 OR MIT | – | – | WL | WL | acadrust → wgpu → wgpu-core → bit-set |
| [bit-set](https://docs.rs/crate/bit-set/0.8.0/source/Cargo.toml) | 0.8.0 | Apache-2.0 OR MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → fancy-regex → bit-set |
| [bit-vec](https://docs.rs/crate/bit-vec/0.8.0/source/Cargo.toml) | 0.8.0 | Apache-2.0 OR MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → fancy-regex → bit-set → bit-vec |
| [bit-vec](https://docs.rs/crate/bit-vec/0.9.1/source/Cargo.toml) | 0.9.1 | Apache-2.0 OR MIT | – | – | WL | WL | acadrust → wgpu → wgpu-core → bit-vec |
| [bitflags](https://docs.rs/crate/bitflags/2.13.2/source/Cargo.toml) | 2.13.2 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → bitflags |
| [block-buffer](https://docs.rs/crate/block-buffer/0.12.1/source/Cargo.toml) | 0.12.1 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → sha2 → digest → block-buffer |
| [block2](https://docs.rs/crate/block2/0.6.2/source/Cargo.toml) | 0.6.2 | MIT | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → block2 |
| [borrow-or-share](https://docs.rs/crate/borrow-or-share/0.2.4/source/Cargo.toml) | 0.2.4 | MIT-0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → referencing → fluent-uri → borrow-or-share |
| [bumpalo](https://docs.rs/crate/bumpalo/3.20.4/source/Cargo.toml) | 3.20.4 | MIT OR Apache-2.0 | – | – | – | – | acadrust → web-time → js-sys → wasm-bindgen → wasm-bindgen-macro → wasm-bindgen-macro-support → bumpalo |
| [bytecount](https://docs.rs/crate/bytecount/0.6.9/source/Cargo.toml) | 0.6.9 | Apache-2.0/MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → bytecount |
| [bytemuck](https://docs.rs/crate/bytemuck/1.25.2/source/Cargo.toml) | 1.25.2 | Zlib OR Apache-2.0 OR MIT | – | – | WL | WL | acadrust → wgpu → bytemuck |
| [bytemuck_derive](https://docs.rs/crate/bytemuck_derive/1.12.1/source/Cargo.toml) | 1.12.1 | Zlib OR Apache-2.0 OR MIT | – | – | WL | WL | acadrust → image → bytemuck → bytemuck_derive |
| [byteorder](https://docs.rs/crate/byteorder/1.5.0/source/Cargo.toml) | 1.5.0 | Unlicense OR MIT | WL | WL | WL | WL | acadrust → byteorder |
| [byteorder-lite](https://docs.rs/crate/byteorder-lite/0.1.0/source/Cargo.toml) | 0.1.0 | Unlicense OR MIT | – | – | WL | WL | acadrust → image → byteorder-lite |
| [cad-mesh](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/crates/cad-mesh/Cargo.toml) | 0.1.0 | Apache-2.0 | WL | WL | WL | WL | solidcore-tess → cad-mesh |
| [cad-nurbs](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/crates/cad-nurbs/Cargo.toml) | 0.1.0 | Apache-2.0 | WL | WL | WL | WL | ocs_geom → solidcore → solidcore-blend → solidcore-kernel → cad-nurbs |
| [cad-values](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/crates/cad-values/Cargo.toml) | 0.1.0 | Apache-2.0 | WL | WL | WL | WL | solidcore-tess → cad-mesh → cad-values |
| [cavalier_contours](https://docs.rs/crate/cavalier_contours/0.7.0/source/Cargo.toml) | 0.7.0 | MIT OR Apache-2.0 | WL | WL | WL | WL | ocs_geom → cavalier_contours |
| [cfg-if](https://docs.rs/crate/cfg-if/1.0.5/source/Cargo.toml) | 1.0.5 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → wgpu → cfg-if |
| [cfg_aliases](https://docs.rs/crate/cfg_aliases/0.2.2/source/Cargo.toml) | 0.2.2 | MIT | – | – | WL | WL | acadrust → wgpu → cfg_aliases |
| [codespan-reporting](https://docs.rs/crate/codespan-reporting/0.13.1/source/Cargo.toml) | 0.13.1 | Apache-2.0 | – | – | WL | WL | acadrust → wgpu → wgpu-core → naga → codespan-reporting |
| [color_quant](https://docs.rs/crate/color_quant/1.1.0/source/Cargo.toml) | 1.1.0 | MIT | – | – | WL | WL | acadrust → image → color_quant |
| [const-oid](https://docs.rs/crate/const-oid/0.10.3/source/Cargo.toml) | 0.10.3 | Apache-2.0 OR MIT | – | WL | – | WL | opencaddocument → sha2 → digest → const-oid |
| [core_detect](https://docs.rs/crate/core_detect/1.0.0/source/Cargo.toml) | 1.0.0 | MIT/Apache-2.0 | WL | WL | WL | WL | acadrust → encoding_rs → core_detect |
| [core_maths](https://docs.rs/crate/core_maths/0.1.1/source/Cargo.toml) | 0.1.1 | MIT | – | – | WL | WL | acadrust → fontdue → ttf-parser → core_maths |
| [cpufeatures](https://docs.rs/crate/cpufeatures/0.3.1/source/Cargo.toml) | 0.3.1 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → sha2 → cpufeatures |
| [crc32fast](https://docs.rs/crate/crc32fast/1.5.6/source/Cargo.toml) | 1.5.6 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → flate2 → crc32fast |
| [crossbeam-deque](https://docs.rs/crate/crossbeam-deque/0.8.8/source/Cargo.toml) | 0.8.8 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → rayon → rayon-core → crossbeam-deque |
| [crossbeam-epoch](https://docs.rs/crate/crossbeam-epoch/0.9.21/source/Cargo.toml) | 0.9.21 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → rayon → rayon-core → crossbeam-deque → crossbeam-epoch |
| [crossbeam-utils](https://docs.rs/crate/crossbeam-utils/0.8.23/source/Cargo.toml) | 0.8.23 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → rayon → rayon-core → crossbeam-utils |
| [crunchy](https://docs.rs/crate/crunchy/0.2.4/source/Cargo.toml) | 0.2.4 | MIT | – | – | – | – | acadrust → image → tiff → half → crunchy |
| [crypto-common](https://docs.rs/crate/crypto-common/0.2.2/source/Cargo.toml) | 0.2.2 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → sha2 → digest → crypto-common |
| [data-encoding](https://docs.rs/crate/data-encoding/2.11.1/source/Cargo.toml) | 2.11.1 | MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → data-encoding |
| [digest](https://docs.rs/crate/digest/0.11.3/source/Cargo.toml) | 0.11.3 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → sha2 → digest |
| [displaydoc](https://docs.rs/crate/displaydoc/0.2.7/source/Cargo.toml) | 0.2.7 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_properties → displaydoc |
| [dlib](https://docs.rs/crate/dlib/0.5.3/source/Cargo.toml) | 0.5.3 | MIT | – | – | L | L | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → wayland-sys → dlib |
| [document-features](https://docs.rs/crate/document-features/0.2.12/source/Cargo.toml) | 0.2.12 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → document-features |
| [earcut](https://docs.rs/crate/earcut/0.4.12/source/Cargo.toml) | 0.4.12 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → earcut |
| [either](https://docs.rs/crate/either/1.19.0/source/Cargo.toml) | 1.19.0 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → rayon → either |
| [email_address](https://docs.rs/crate/email_address/0.2.10/source/Cargo.toml) | 0.2.10 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → email_address |
| [encoding_rs](https://docs.rs/crate/encoding_rs/0.8.44/source/Cargo.toml) | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause | WL | WL | WL | WL | acadrust → encoding_rs |
| [equivalent](https://docs.rs/crate/equivalent/1.0.3/source/Cargo.toml) | 1.0.3 | Apache-2.0 OR MIT | WL | WL | WL | WL | acadrust → indexmap → equivalent |
| [fancy-regex](https://docs.rs/crate/fancy-regex/0.19.2/source/Cargo.toml) | 0.19.2 | MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → fancy-regex |
| [fax](https://docs.rs/crate/fax/0.2.7/source/Cargo.toml) | 0.2.7 | MIT | – | – | WL | WL | acadrust → image → tiff → fax |
| [fdeflate](https://docs.rs/crate/fdeflate/0.3.7/source/Cargo.toml) | 0.3.7 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → image → png → fdeflate |
| [flate2](https://docs.rs/crate/flate2/1.1.11/source/Cargo.toml) | 1.1.11 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → flate2 |
| [fluent-uri](https://docs.rs/crate/fluent-uri/0.4.1/source/Cargo.toml) | 0.4.1 | MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → referencing → fluent-uri |
| [fnv](https://docs.rs/crate/fnv/1.0.7/source/Cargo.toml) | 1.0.7 | Apache-2.0 / MIT | – | WL | – | WL | opencaddocument → ifccad → uriparse → fnv |
| [foldhash](https://docs.rs/crate/foldhash/0.1.5/source/Cargo.toml) | 0.1.5 | Zlib | – | – | WL | WL | acadrust → fontdue → hashbrown → foldhash |
| [foldhash](https://docs.rs/crate/foldhash/0.2.0/source/Cargo.toml) | 0.2.0 | Zlib | WL | WL | WL | WL | ocs_tin → foldhash |
| [fontdue](https://docs.rs/crate/fontdue/0.9.5/source/Cargo.toml) | 0.9.5 | MIT OR Apache-2.0 OR Zlib | – | – | WL | WL | acadrust → fontdue |
| [fpmath](https://docs.rs/crate/fpmath/0.1.1/source/Cargo.toml) | 0.1.1 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → fpmath |
| [fraction](https://docs.rs/crate/fraction/0.15.4/source/Cargo.toml) | 0.15.4 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → fraction |
| [futures-core](https://docs.rs/crate/futures-core/0.3.34/source/Cargo.toml) | 0.3.34 | MIT OR Apache-2.0 | – | – | – | – | acadrust → wgpu → wasm-bindgen-futures → futures-util → futures-core |
| [futures-task](https://docs.rs/crate/futures-task/0.3.34/source/Cargo.toml) | 0.3.34 | MIT OR Apache-2.0 | – | – | – | – | acadrust → wgpu → wasm-bindgen-futures → futures-util → futures-task |
| [futures-util](https://docs.rs/crate/futures-util/0.3.34/source/Cargo.toml) | 0.3.34 | MIT OR Apache-2.0 | – | – | – | – | acadrust → wgpu → wasm-bindgen-futures → futures-util |
| [getrandom](https://docs.rs/crate/getrandom/0.3.4/source/Cargo.toml) | 0.3.4 | MIT OR Apache-2.0 | – | – | – | – | opencaddocument → ifccad → jsonschema → getrandom |
| [getrandom](https://docs.rs/crate/getrandom/0.4.3/source/Cargo.toml) | 0.4.3 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → ahash → getrandom |
| [gif](https://docs.rs/crate/gif/0.14.2/source/Cargo.toml) | 0.14.2 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → image → gif |
| [gl_generator](https://docs.rs/crate/gl_generator/0.14.0/source/Cargo.toml) | 0.14.0 | Apache-2.0 | – | – | W | W | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → glutin_wgl_sys → gl_generator |
| [glow](https://docs.rs/crate/glow/0.17.0/source/Cargo.toml) | 0.17.0 | MIT OR Apache-2.0 OR Zlib | – | – | WL | WL | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → glow |
| [glutin_wgl_sys](https://docs.rs/crate/glutin_wgl_sys/0.6.1/source/Cargo.toml) | 0.6.1 | Apache-2.0 | – | – | W | W | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → glutin_wgl_sys |
| [gpu-allocator](https://docs.rs/crate/gpu-allocator/0.28.0/source/Cargo.toml) | 0.28.0 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → gpu-allocator |
| [half](https://docs.rs/crate/half/2.7.1/source/Cargo.toml) | 2.7.1 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → image → tiff → half |
| [hashbrown](https://docs.rs/crate/hashbrown/0.15.5/source/Cargo.toml) | 0.15.5 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → fontdue → hashbrown |
| [hashbrown](https://docs.rs/crate/hashbrown/0.16.1/source/Cargo.toml) | 0.16.1 | MIT OR Apache-2.0 | WL | WL | WL | WL | ocs_geom → solidcore → solidcore-blend → solidcore-kernel → spade → hashbrown |
| [hashbrown](https://docs.rs/crate/hashbrown/0.17.2/source/Cargo.toml) | 0.17.2 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → wgpu → hashbrown |
| [heck](https://docs.rs/crate/heck/0.5.0/source/Cargo.toml) | 0.5.0 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → strum → strum_macros → heck |
| [hybrid-array](https://docs.rs/crate/hybrid-array/0.4.15/source/Cargo.toml) | 0.4.15 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → sha2 → digest → block-buffer → hybrid-array |
| [i_float](https://docs.rs/crate/i_float/5.0.0/source/Cargo.toml) | 5.0.0 | MIT | WL | WL | WL | WL | ocs_geom → i_overlay → i_float |
| [i_key_sort](https://docs.rs/crate/i_key_sort/0.12.0/source/Cargo.toml) | 0.12.0 | MIT | WL | WL | WL | WL | ocs_geom → i_overlay → i_key_sort |
| [i_overlay](https://docs.rs/crate/i_overlay/9.2.0/source/Cargo.toml) | 9.2.0 | MIT OR Apache-2.0 | WL | WL | WL | WL | ocs_geom → i_overlay |
| [i_shape](https://docs.rs/crate/i_shape/5.0.0/source/Cargo.toml) | 5.0.0 | MIT | WL | WL | WL | WL | ocs_geom → i_overlay → i_shape |
| [i_tree](https://docs.rs/crate/i_tree/0.20.0/source/Cargo.toml) | 0.20.0 | MIT | WL | WL | WL | WL | ocs_geom → i_overlay → i_tree |
| [icu_collections](https://docs.rs/crate/icu_collections/2.4.0/source/Cargo.toml) | 2.4.0 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → icu_collections |
| [icu_locale_core](https://docs.rs/crate/icu_locale_core/2.4.0/source/Cargo.toml) | 2.4.0 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_properties → icu_locale_core |
| [icu_normalizer](https://docs.rs/crate/icu_normalizer/2.4.0/source/Cargo.toml) | 2.4.0 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer |
| [icu_normalizer_data](https://docs.rs/crate/icu_normalizer_data/2.4.0/source/Cargo.toml) | 2.4.0 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → icu_normalizer_data |
| [icu_properties](https://docs.rs/crate/icu_properties/2.4.0/source/Cargo.toml) | 2.4.0 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_properties |
| [icu_properties_data](https://docs.rs/crate/icu_properties_data/2.4.0/source/Cargo.toml) | 2.4.0 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_properties → icu_properties_data |
| [icu_provider](https://docs.rs/crate/icu_provider/2.4.0/source/Cargo.toml) | 2.4.0 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → icu_provider |
| [idna](https://docs.rs/crate/idna/1.1.0/source/Cargo.toml) | 1.1.0 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna |
| [idna_adapter](https://docs.rs/crate/idna_adapter/1.2.2/source/Cargo.toml) | 1.2.2 | Apache-2.0 OR MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter |
| [ifccad](https://github.com/OpenAEC-Foundation/ifccad/blob/09cbd01eda99254665c714afe252366483751b2d/Cargo.toml) | 2026.50.0 | MPL-2.0 | – | WL | – | WL | opencaddocument → ifccad |
| [image](https://docs.rs/crate/image/0.25.10/source/Cargo.toml) | 0.25.10 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → image |
| [indexmap](https://docs.rs/crate/indexmap/2.14.2/source/Cargo.toml) | 2.14.2 | Apache-2.0 OR MIT | WL | WL | WL | WL | acadrust → indexmap |
| [itoa](https://docs.rs/crate/itoa/1.0.19/source/Cargo.toml) | 1.0.19 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → itoa |
| [jni-sys](https://docs.rs/crate/jni-sys/0.3.1/source/Cargo.toml) | 0.3.1 | MIT OR Apache-2.0 | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → ndk-sys → jni-sys |
| [jni-sys](https://docs.rs/crate/jni-sys/0.4.1/source/Cargo.toml) | 0.4.1 | MIT OR Apache-2.0 | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → ndk-sys → jni-sys → jni-sys |
| [jni-sys-macros](https://docs.rs/crate/jni-sys-macros/0.4.1/source/Cargo.toml) | 0.4.1 | MIT OR Apache-2.0 | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → ndk-sys → jni-sys → jni-sys → jni-sys-macros |
| [js-sys](https://docs.rs/crate/js-sys/0.3.85/source/Cargo.toml) | 0.3.85 | MIT OR Apache-2.0 | – | – | – | – | acadrust → wgpu → js-sys |
| [jsonschema](https://docs.rs/crate/jsonschema/0.49.9/source/Cargo.toml) | 0.49.9 | MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema |
| [jsonschema-regex](https://docs.rs/crate/jsonschema-regex/0.49.9/source/Cargo.toml) | 0.49.9 | MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → jsonschema-regex |
| [jsonschema-value](https://docs.rs/crate/jsonschema-value/0.49.9/source/Cargo.toml) | 0.49.9 | MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → jsonschema-value |
| [khronos-egl](https://docs.rs/crate/khronos-egl/6.0.0/source/Cargo.toml) | 6.0.0 | MIT/Apache-2.0 | – | – | WL | WL | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → khronos-egl |
| [khronos_api](https://docs.rs/crate/khronos_api/3.1.0/source/Cargo.toml) | 3.1.0 | Apache-2.0 | – | – | W | W | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → glutin_wgl_sys → gl_generator → khronos_api |
| [lazy_static](https://docs.rs/crate/lazy_static/1.5.1/source/Cargo.toml) | 1.5.1 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → uriparse → lazy_static |
| [libc](https://docs.rs/crate/libc/0.2.191/source/Cargo.toml) | 0.2.191 | MIT OR Apache-2.0 | L | L | WL | WL | acadrust → memmap2 → libc |
| [libloading](https://docs.rs/crate/libloading/0.8.9/source/Cargo.toml) | 0.8.9 | ISC | – | – | WL | WL | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → libloading |
| [libm](https://docs.rs/crate/libm/0.2.16/source/Cargo.toml) | 0.2.16 | MIT | WL | WL | WL | WL | ocs_geom → i_overlay → i_float → libm |
| [litemap](https://docs.rs/crate/litemap/0.8.3/source/Cargo.toml) | 0.8.3 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → icu_provider → icu_locale_core → litemap |
| [litrs](https://docs.rs/crate/litrs/1.1.0/source/Cargo.toml) | 1.1.0 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → document-features → litrs |
| [lock_api](https://docs.rs/crate/lock_api/0.4.14/source/Cargo.toml) | 0.4.14 | MIT OR Apache-2.0 | – | WL | WL | WL | acadrust → wgpu → parking_lot → lock_api |
| [log](https://docs.rs/crate/log/0.4.35/source/Cargo.toml) | 0.4.35 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → log |
| [memchr](https://docs.rs/crate/memchr/2.8.3/source/Cargo.toml) | 2.8.3 | Unlicense OR MIT | WL | WL | WL | WL | acadrust → memchr |
| [memmap2](https://docs.rs/crate/memmap2/0.9.12/source/Cargo.toml) | 0.9.12 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → memmap2 |
| [micromap](https://docs.rs/crate/micromap/0.3.0/source/Cargo.toml) | 0.3.0 | MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → referencing → micromap |
| [minicbor](https://docs.rs/crate/minicbor/2.3.0/source/Cargo.toml) | 2.3.0 | BlueOak-1.0.0 | – | WL | – | WL | opencaddocument → ifccad → minicbor |
| [minimal-lexical](https://docs.rs/crate/minimal-lexical/0.2.1/source/Cargo.toml) | 0.2.1 | MIT/Apache-2.0 | WL | WL | WL | WL | acadrust → nom → minimal-lexical |
| [miniz_oxide](https://docs.rs/crate/miniz_oxide/0.8.9/source/Cargo.toml) | 0.8.9 | MIT OR Zlib OR Apache-2.0 | – | – | WL | WL | acadrust → image → png → miniz_oxide |
| [miniz_oxide](https://docs.rs/crate/miniz_oxide/0.9.1/source/Cargo.toml) | 0.9.1 | MIT OR Zlib OR Apache-2.0 | WL | WL | WL | WL | acadrust → flate2 → miniz_oxide |
| [moxcms](https://docs.rs/crate/moxcms/0.8.1/source/Cargo.toml) | 0.8.1 | BSD-3-Clause OR Apache-2.0 | – | – | WL | WL | acadrust → image → moxcms |
| [multiversion_no_op](https://docs.rs/crate/multiversion_no_op/1.0.0/source/Cargo.toml) | 1.0.0 | Apache-2.0 OR MIT | WL | WL | WL | WL | acadrust → encoding_rs → multiversion_no_op |
| [naga](https://docs.rs/crate/naga/30.0.2/source/Cargo.toml) | 30.0.2 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → wgpu-core → naga |
| [naga-types](https://docs.rs/crate/naga-types/30.0.2/source/Cargo.toml) | 30.0.2 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → wgpu-core → naga-types |
| [ndk-sys](https://docs.rs/crate/ndk-sys/0.6.0+11769913/source/Cargo.toml) | 0.6.0+11769913 | MIT OR Apache-2.0 | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → ndk-sys |
| [nom](https://docs.rs/crate/nom/7.1.3/source/Cargo.toml) | 7.1.3 | MIT | WL | WL | WL | WL | acadrust → nom |
| [num](https://docs.rs/crate/num/0.4.3/source/Cargo.toml) | 0.4.3 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → fraction → num |
| [num-bigint](https://docs.rs/crate/num-bigint/0.4.8/source/Cargo.toml) | 0.4.8 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → num-bigint |
| [num-cmp](https://docs.rs/crate/num-cmp/0.1.0/source/Cargo.toml) | 0.1.0 | MIT/Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → num-cmp |
| [num-complex](https://docs.rs/crate/num-complex/0.4.6/source/Cargo.toml) | 0.4.6 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → fraction → num → num-complex |
| [num-integer](https://docs.rs/crate/num-integer/0.1.47/source/Cargo.toml) | 0.1.47 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → fraction → num → num-integer |
| [num-iter](https://docs.rs/crate/num-iter/0.1.46/source/Cargo.toml) | 0.1.46 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → fraction → num → num-iter |
| [num-rational](https://docs.rs/crate/num-rational/0.4.2/source/Cargo.toml) | 0.4.2 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → num-rational |
| [num-traits](https://docs.rs/crate/num-traits/0.2.19/source/Cargo.toml) | 0.2.19 | MIT OR Apache-2.0 | WL | WL | WL | WL | opencaddocument → num-traits |
| [objc2](https://docs.rs/crate/objc2/0.6.5/source/Cargo.toml) | 0.6.5 | MIT | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → objc2 |
| [objc2-core-foundation](https://docs.rs/crate/objc2-core-foundation/0.3.2/source/Cargo.toml) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → objc2-core-foundation |
| [objc2-core-graphics](https://docs.rs/crate/objc2-core-graphics/0.3.2/source/Cargo.toml) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → objc2-core-graphics |
| [objc2-encode](https://docs.rs/crate/objc2-encode/4.1.0/source/Cargo.toml) | 4.1.0 | MIT | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → block2 → objc2 → objc2-encode |
| [objc2-foundation](https://docs.rs/crate/objc2-foundation/0.3.2/source/Cargo.toml) | 0.3.2 | MIT | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → objc2-foundation |
| [objc2-metal](https://docs.rs/crate/objc2-metal/0.3.2/source/Cargo.toml) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → objc2-metal |
| [objc2-quartz-core](https://docs.rs/crate/objc2-quartz-core/0.3.2/source/Cargo.toml) | 0.3.2 | Zlib OR Apache-2.0 OR MIT | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → objc2-quartz-core |
| [ocs_geom](https://github.com/HakanSeven12/OpenCADStudio/blob/e147cde5a4b18ff3cc1b4887cfc48dc282d4837a/crates/ocs_geom/Cargo.toml) | 0.1.0 | MPL-2.0 | WL | WL | WL | WL | ocs_geom |
| [ocs_tin](https://github.com/HakanSeven12/OpenCADStudio/blob/e147cde5a4b18ff3cc1b4887cfc48dc282d4837a/crates/ocs_tin/Cargo.toml) | 0.1.0 | MPL-2.0 | WL | WL | WL | WL | ocs_tin |
| [oem_cp](https://docs.rs/crate/oem_cp/2.1.2/source/Cargo.toml) | 2.1.2 | MIT | WL | WL | WL | WL | acadrust → oem_cp |
| [once_cell](https://docs.rs/crate/once_cell/1.21.4/source/Cargo.toml) | 1.21.4 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → once_cell |
| [opencaddocument](https://github.com/HakanSeven12/opencaddocument/blob/6e9a20acf654bce56029248d964a68908b873cac/Cargo.toml) | 0.1.0 | MPL-2.0 | WL | WL | WL | WL | opencaddocument |
| [ordered-float](https://docs.rs/crate/ordered-float/5.5.1/source/Cargo.toml) | 5.5.1 | MIT | – | – | WL | WL | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → ordered-float |
| [outref](https://docs.rs/crate/outref/0.5.2/source/Cargo.toml) | 0.5.2 | MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → uuid-simd → outref |
| [parking_lot](https://docs.rs/crate/parking_lot/0.12.5/source/Cargo.toml) | 0.12.5 | MIT OR Apache-2.0 | – | WL | WL | WL | acadrust → wgpu → parking_lot |
| [parking_lot_core](https://docs.rs/crate/parking_lot_core/0.9.12/source/Cargo.toml) | 0.9.12 | MIT OR Apache-2.0 | – | WL | WL | WL | acadrust → wgpu → parking_lot → parking_lot_core |
| [percent-encoding](https://docs.rs/crate/percent-encoding/2.3.2/source/Cargo.toml) | 2.3.2 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → percent-encoding |
| [phf](https://docs.rs/crate/phf/0.11.3/source/Cargo.toml) | 0.11.3 | MIT | WL | WL | WL | WL | acadrust → oem_cp → phf |
| [phf_shared](https://docs.rs/crate/phf_shared/0.11.3/source/Cargo.toml) | 0.11.3 | MIT | WL | WL | WL | WL | acadrust → oem_cp → phf → phf_shared |
| [pin-project-lite](https://docs.rs/crate/pin-project-lite/0.2.19/source/Cargo.toml) | 0.2.19 | Apache-2.0 OR MIT | – | – | – | – | acadrust → wgpu → wasm-bindgen-futures → futures-util → pin-project-lite |
| [pkg-config](https://docs.rs/crate/pkg-config/0.3.34/source/Cargo.toml) | 0.3.34 | MIT OR Apache-2.0 | – | – | L | L | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → khronos-egl → pkg-config |
| [png](https://docs.rs/crate/png/0.18.1/source/Cargo.toml) | 0.18.1 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → image → png |
| [pollster](https://docs.rs/crate/pollster/0.4.0/source/Cargo.toml) | 0.4.0 | Apache-2.0/MIT | – | – | WL | WL | acadrust → pollster |
| [portable-atomic](https://docs.rs/crate/portable-atomic/1.15.0/source/Cargo.toml) | 1.15.0 | Apache-2.0 OR MIT | – | – | – | – | acadrust → wgpu → portable-atomic |
| [portable-atomic-util](https://docs.rs/crate/portable-atomic-util/0.2.8/source/Cargo.toml) | 0.2.8 | Apache-2.0 OR MIT | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → portable-atomic-util |
| [potential_utf](https://docs.rs/crate/potential_utf/0.1.6/source/Cargo.toml) | 0.1.6 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → icu_collections → potential_utf |
| [presser](https://docs.rs/crate/presser/0.3.1/source/Cargo.toml) | 0.3.1 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → gpu-allocator → presser |
| [proc-macro2](https://docs.rs/crate/proc-macro2/1.0.107/source/Cargo.toml) | 1.0.107 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → serde → serde_derive → proc-macro2 |
| [profiling](https://docs.rs/crate/profiling/1.0.18/source/Cargo.toml) | 1.0.18 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → profiling |
| [pxfm](https://docs.rs/crate/pxfm/0.1.30/source/Cargo.toml) | 0.1.30 | BSD-3-Clause OR Apache-2.0 | – | – | WL | WL | acadrust → image → moxcms → pxfm |
| [quick-error](https://docs.rs/crate/quick-error/2.0.1/source/Cargo.toml) | 2.0.1 | MIT/Apache-2.0 | – | – | WL | WL | acadrust → image → tiff → quick-error |
| [quote](https://docs.rs/crate/quote/1.0.47/source/Cargo.toml) | 1.0.47 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → serde → serde_derive → quote |
| [r-efi](https://docs.rs/crate/r-efi/5.3.0/source/Cargo.toml) | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | – | – | – | – | opencaddocument → ifccad → jsonschema → getrandom → r-efi |
| [r-efi](https://docs.rs/crate/r-efi/6.0.0/source/Cargo.toml) | 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | – | – | – | – | opencaddocument → ifccad → jsonschema → ahash → getrandom → r-efi |
| [range-alloc](https://docs.rs/crate/range-alloc/0.1.5/source/Cargo.toml) | 0.1.5 | MIT OR Apache-2.0 | – | – | W | W | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → range-alloc |
| [raw-window-handle](https://docs.rs/crate/raw-window-handle/0.6.2/source/Cargo.toml) | 0.6.2 | MIT OR Apache-2.0 OR Zlib | – | – | WL | WL | acadrust → wgpu → raw-window-handle |
| [raw-window-metal](https://docs.rs/crate/raw-window-metal/1.1.0/source/Cargo.toml) | 1.1.0 | MIT OR Apache-2.0 | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → raw-window-metal |
| [rayon](https://docs.rs/crate/rayon/1.12.0/source/Cargo.toml) | 1.12.0 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → rayon |
| [rayon-core](https://docs.rs/crate/rayon-core/1.13.0/source/Cargo.toml) | 1.13.0 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → rayon → rayon-core |
| [redox_syscall](https://docs.rs/crate/redox_syscall/0.5.18/source/Cargo.toml) | 0.5.18 | MIT | – | – | – | – | acadrust → wgpu → parking_lot → parking_lot_core → redox_syscall |
| [ref-cast](https://docs.rs/crate/ref-cast/1.0.27/source/Cargo.toml) | 1.0.27 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → referencing → fluent-uri → ref-cast |
| [ref-cast-impl](https://docs.rs/crate/ref-cast-impl/1.0.27/source/Cargo.toml) | 1.0.27 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → referencing → fluent-uri → ref-cast → ref-cast-impl |
| [referencing](https://docs.rs/crate/referencing/0.49.9/source/Cargo.toml) | 0.49.9 | MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → referencing |
| [regex](https://docs.rs/crate/regex/1.13.2/source/Cargo.toml) | 1.13.2 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → regex |
| [regex-automata](https://docs.rs/crate/regex-automata/0.4.19/source/Cargo.toml) | 0.4.19 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → regex → regex-automata |
| [regex-syntax](https://docs.rs/crate/regex-syntax/0.8.12/source/Cargo.toml) | 0.8.12 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → regex → regex-syntax |
| [renderdoc-sys](https://docs.rs/crate/renderdoc-sys/1.1.0/source/Cargo.toml) | 1.1.0 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → renderdoc-sys |
| [rmp](https://docs.rs/crate/rmp/0.8.15/source/Cargo.toml) | 0.8.15 | MIT | – | WL | – | WL | opencaddocument → rmp-serde → rmp |
| [rmp-serde](https://docs.rs/crate/rmp-serde/1.3.0/source/Cargo.toml) | 1.3.0 | MIT | – | WL | – | WL | opencaddocument → rmp-serde |
| [robust](https://docs.rs/crate/robust/1.2.0/source/Cargo.toml) | 1.2.0 | MIT OR Apache-2.0 | WL | WL | WL | WL | ocs_geom → solidcore → solidcore-blend → solidcore-kernel → spade → robust |
| [rustc-hash](https://docs.rs/crate/rustc-hash/1.1.0/source/Cargo.toml) | 1.1.0 | Apache-2.0/MIT | – | – | WL | WL | acadrust → wgpu → wgpu-core → rustc-hash |
| [rustc-hash](https://docs.rs/crate/rustc-hash/2.1.3/source/Cargo.toml) | 2.1.3 | Apache-2.0 OR MIT | WL | WL | WL | WL | ocs_geom → rustc-hash |
| [rustversion](https://docs.rs/crate/rustversion/1.0.23/source/Cargo.toml) | 1.0.23 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → encoding_rs → rustversion |
| [ryu](https://docs.rs/crate/ryu/1.0.23/source/Cargo.toml) | 1.0.23 | Apache-2.0 OR BSL-1.0 | WL | WL | WL | WL | acadrust → ryu |
| [scopeguard](https://docs.rs/crate/scopeguard/1.2.0/source/Cargo.toml) | 1.2.0 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → encoding_rs → scopeguard |
| [serde](https://docs.rs/crate/serde/1.0.230/source/Cargo.toml) | 1.0.230 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → serde |
| [serde_core](https://docs.rs/crate/serde_core/1.0.230/source/Cargo.toml) | 1.0.230 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → serde → serde_core |
| [serde_derive](https://docs.rs/crate/serde_derive/1.0.230/source/Cargo.toml) | 1.0.230 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → serde → serde_derive |
| [serde_ignored](https://docs.rs/crate/serde_ignored/0.1.14/source/Cargo.toml) | 0.1.14 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → serde_ignored |
| [serde_json](https://docs.rs/crate/serde_json/1.0.157/source/Cargo.toml) | 1.0.157 | MIT OR Apache-2.0 | WL | WL | WL | WL | opencaddocument → serde_json |
| [sha2](https://docs.rs/crate/sha2/0.11.1/source/Cargo.toml) | 0.11.1 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → sha2 |
| [simd-adler32](https://docs.rs/crate/simd-adler32/0.3.10/source/Cargo.toml) | 0.3.10 | MIT | WL | WL | WL | WL | acadrust → flate2 → miniz_oxide → simd-adler32 |
| [simdutf8](https://docs.rs/crate/simdutf8/0.1.5/source/Cargo.toml) | 0.1.5 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → encoding_rs → simdutf8 |
| [siphasher](https://docs.rs/crate/siphasher/1.0.4/source/Cargo.toml) | 1.0.4 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → oem_cp → phf → phf_shared → siphasher |
| [slab](https://docs.rs/crate/slab/0.4.12/source/Cargo.toml) | 0.4.12 | MIT | – | – | – | – | acadrust → wgpu → wasm-bindgen-futures → futures-util → slab |
| [slotmap](https://docs.rs/crate/slotmap/1.1.1/source/Cargo.toml) | 1.1.1 | Zlib | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → glow → slotmap |
| [smallvec](https://docs.rs/crate/smallvec/1.16.6/source/Cargo.toml) | 1.16.6 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → wgpu → smallvec |
| [solidcore](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/crates/solidcore/Cargo.toml) | 1.0.1 | Apache-2.0 | WL | WL | WL | WL | solidcore |
| [solidcore-blend](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/crates/solidcore-blend/Cargo.toml) | 1.0.1 | Apache-2.0 | WL | WL | WL | WL | ocs_geom → solidcore → solidcore-blend |
| [solidcore-convert](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/crates/solidcore-convert/Cargo.toml) | 0.1.0 | Apache-2.0 | WL | WL | WL | WL | solidcore-convert |
| [solidcore-failure](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/crates/solidcore-failure/Cargo.toml) | 0.1.0 | Apache-2.0 | WL | WL | WL | WL | ocs_geom → solidcore → solidcore-blend → solidcore-kernel → solidcore-failure |
| [solidcore-kernel](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/crates/solidcore-kernel/Cargo.toml) | 1.0.1 | Apache-2.0 | WL | WL | WL | WL | ocs_geom → solidcore → solidcore-kernel |
| [solidcore-offset](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/crates/solidcore-offset/Cargo.toml) | 1.0.1 | Apache-2.0 | WL | WL | WL | WL | ocs_geom → solidcore → solidcore-offset |
| [solidcore-ops](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/crates/solidcore-ops/Cargo.toml) | 0.1.0 | Apache-2.0 | WL | WL | WL | WL | solidcore-ops |
| [solidcore-record](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/crates/solidcore-record/Cargo.toml) | 0.1.0 | Apache-2.0 | WL | WL | WL | WL | solidcore-record |
| [solidcore-step](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/crates/solidcore-step/Cargo.toml) | 0.1.0 | Apache-2.0 | WL | WL | WL | WL | solidcore-step |
| [solidcore-sweep](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/crates/solidcore-sweep/Cargo.toml) | 1.0.1 | Apache-2.0 | WL | WL | WL | WL | ocs_geom → solidcore → solidcore-sweep |
| [solidcore-tess](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/crates/solidcore-tess/Cargo.toml) | 0.1.0 | Apache-2.0 | WL | WL | WL | WL | solidcore-tess |
| [spade](https://docs.rs/crate/spade/2.15.1/source/Cargo.toml) | 2.15.1 | MIT OR Apache-2.0 | WL | WL | WL | WL | ocs_geom → spade |
| [spirv](https://docs.rs/crate/spirv/0.4.0+sdk-1.4.341.0/source/Cargo.toml) | 0.4.0+sdk-1.4.341.0 | Apache-2.0 | – | – | WL | WL | acadrust → wgpu → wgpu-core → naga → spirv |
| [stable_deref_trait](https://docs.rs/crate/stable_deref_trait/1.2.1/source/Cargo.toml) | 1.2.1 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → icu_collections → potential_utf → zerovec → yoke → stable_deref_trait |
| [static_aabb2d_index](https://docs.rs/crate/static_aabb2d_index/2.1.0/source/Cargo.toml) | 2.1.0 | MIT OR Apache-2.0 | WL | WL | WL | WL | ocs_geom → cavalier_contours → static_aabb2d_index |
| [static_assertions](https://docs.rs/crate/static_assertions/1.1.0/source/Cargo.toml) | 1.1.0 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → static_assertions |
| [strum](https://docs.rs/crate/strum/0.28.0/source/Cargo.toml) | 0.28.0 | MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → strum |
| [strum_macros](https://docs.rs/crate/strum_macros/0.28.0/source/Cargo.toml) | 0.28.0 | MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → strum → strum_macros |
| [syn](https://docs.rs/crate/syn/2.0.119/source/Cargo.toml) | 2.0.119 | MIT OR Apache-2.0 | – | WL | WL | WL | opencaddocument → ifccad → thiserror → thiserror-impl → syn |
| [syn](https://docs.rs/crate/syn/3.0.10/source/Cargo.toml) | 3.0.10 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → serde → serde_derive → syn |
| [synstructure](https://docs.rs/crate/synstructure/0.14.0/source/Cargo.toml) | 0.14.0 | MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → icu_collections → potential_utf → zerovec → yoke → yoke-derive → synstructure |
| [thiserror](https://docs.rs/crate/thiserror/1.0.69/source/Cargo.toml) | 1.0.69 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → thiserror |
| [thiserror](https://docs.rs/crate/thiserror/2.0.21/source/Cargo.toml) | 2.0.21 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → thiserror |
| [thiserror-impl](https://docs.rs/crate/thiserror-impl/1.0.69/source/Cargo.toml) | 1.0.69 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → thiserror → thiserror-impl |
| [thiserror-impl](https://docs.rs/crate/thiserror-impl/2.0.21/source/Cargo.toml) | 2.0.21 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → thiserror → thiserror-impl |
| [tiff](https://docs.rs/crate/tiff/0.11.3/source/Cargo.toml) | 0.11.3 | MIT | – | – | WL | WL | acadrust → image → tiff |
| [tinystr](https://docs.rs/crate/tinystr/0.8.5/source/Cargo.toml) | 0.8.5 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → icu_provider → icu_locale_core → tinystr |
| [ttf-parser](https://docs.rs/crate/ttf-parser/0.25.1/source/Cargo.toml) | 0.25.1 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → fontdue → ttf-parser |
| [typenum](https://docs.rs/crate/typenum/1.20.1/source/Cargo.toml) | 1.20.1 | MIT OR Apache-2.0 | – | WL | – | WL | opencaddocument → sha2 → digest → block-buffer → hybrid-array → typenum |
| [unicode-general-category](https://docs.rs/crate/unicode-general-category/1.1.0/source/Cargo.toml) | 1.1.0 | Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → unicode-general-category |
| [unicode-ident](https://docs.rs/crate/unicode-ident/1.0.27/source/Cargo.toml) | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | WL | WL | WL | WL | acadrust → wgpu → wgpu-core → naga → unicode-ident |
| [unicode-width](https://docs.rs/crate/unicode-width/0.2.3/source/Cargo.toml) | 0.2.3 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → wgpu-core → naga → codespan-reporting → unicode-width |
| [uriparse](https://docs.rs/crate/uriparse/0.6.4/source/Cargo.toml) | 0.6.4 | MIT | – | WL | – | WL | opencaddocument → ifccad → uriparse |
| [utf8_iter](https://docs.rs/crate/utf8_iter/1.1.0/source/Cargo.toml) | 1.1.0 | Apache-2.0 OR MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → utf8_iter |
| [utf_types](https://docs.rs/crate/utf_types/1.0.0/source/Cargo.toml) | 1.0.0 | Apache-2.0 OR MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → icu_collections → utf8_iter → utf_types |
| [uuid-simd](https://docs.rs/crate/uuid-simd/0.8.0/source/Cargo.toml) | 0.8.0 | MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → uuid-simd |
| [version_check](https://docs.rs/crate/version_check/0.9.5/source/Cargo.toml) | 0.9.5 | MIT/Apache-2.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → ahash → version_check |
| [vsimd](https://docs.rs/crate/vsimd/0.8.0/source/Cargo.toml) | 0.8.0 | MIT | – | WL | – | WL | opencaddocument → ifccad → jsonschema → uuid-simd → vsimd |
| [wasip2](https://docs.rs/crate/wasip2/1.0.4+wasi-0.2.12/source/Cargo.toml) | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | – | – | – | – | opencaddocument → ifccad → jsonschema → getrandom → wasip2 |
| [wasm-bindgen](https://docs.rs/crate/wasm-bindgen/0.2.108/source/Cargo.toml) | 0.2.108 | MIT OR Apache-2.0 | – | – | – | – | acadrust → wgpu → wasm-bindgen |
| [wasm-bindgen-futures](https://docs.rs/crate/wasm-bindgen-futures/0.4.58/source/Cargo.toml) | 0.4.58 | MIT OR Apache-2.0 | – | – | – | – | acadrust → wgpu → wasm-bindgen-futures |
| [wasm-bindgen-macro](https://docs.rs/crate/wasm-bindgen-macro/0.2.108/source/Cargo.toml) | 0.2.108 | MIT OR Apache-2.0 | – | – | – | – | acadrust → web-time → js-sys → wasm-bindgen → wasm-bindgen-macro |
| [wasm-bindgen-macro-support](https://docs.rs/crate/wasm-bindgen-macro-support/0.2.108/source/Cargo.toml) | 0.2.108 | MIT OR Apache-2.0 | – | – | – | – | acadrust → web-time → js-sys → wasm-bindgen → wasm-bindgen-macro → wasm-bindgen-macro-support |
| [wasm-bindgen-shared](https://docs.rs/crate/wasm-bindgen-shared/0.2.108/source/Cargo.toml) | 0.2.108 | MIT OR Apache-2.0 | – | – | – | – | acadrust → web-time → js-sys → wasm-bindgen → wasm-bindgen-shared |
| [wayland-sys](https://docs.rs/crate/wayland-sys/0.31.11/source/Cargo.toml) | 0.31.11 | MIT | – | – | L | L | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → wayland-sys |
| [web-sys](https://docs.rs/crate/web-sys/0.3.85/source/Cargo.toml) | 0.3.85 | MIT OR Apache-2.0 | – | – | – | – | acadrust → wgpu → web-sys |
| [web-time](https://docs.rs/crate/web-time/1.1.0/source/Cargo.toml) | 1.1.0 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → web-time |
| [weezl](https://docs.rs/crate/weezl/0.1.12/source/Cargo.toml) | 0.1.12 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → image → gif → weezl |
| [wgpu](https://docs.rs/crate/wgpu/30.0.0/source/Cargo.toml) | 30.0.0 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu |
| [wgpu-core](https://docs.rs/crate/wgpu-core/30.0.2/source/Cargo.toml) | 30.0.2 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → wgpu-core |
| [wgpu-core-deps-apple](https://docs.rs/crate/wgpu-core-deps-apple/30.0.2/source/Cargo.toml) | 30.0.2 | MIT OR Apache-2.0 | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple |
| [wgpu-core-deps-emscripten](https://docs.rs/crate/wgpu-core-deps-emscripten/30.0.2/source/Cargo.toml) | 30.0.2 | MIT OR Apache-2.0 | – | – | – | – | acadrust → wgpu → wgpu-core → wgpu-core-deps-emscripten |
| [wgpu-core-deps-windows-linux-android](https://docs.rs/crate/wgpu-core-deps-windows-linux-android/30.0.2/source/Cargo.toml) | 30.0.2 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → wgpu-core → wgpu-core-deps-windows-linux-android |
| [wgpu-hal](https://docs.rs/crate/wgpu-hal/30.0.0/source/Cargo.toml) | 30.0.0 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → wgpu-hal |
| [wgpu-naga-bridge](https://docs.rs/crate/wgpu-naga-bridge/30.0.2/source/Cargo.toml) | 30.0.2 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → wgpu-core → wgpu-naga-bridge |
| [wgpu-types](https://docs.rs/crate/wgpu-types/30.0.0/source/Cargo.toml) | 30.0.0 | MIT OR Apache-2.0 | – | – | WL | WL | acadrust → wgpu → wgpu-types |
| [whichever](https://docs.rs/crate/whichever/0.7.3/source/Cargo.toml) | 0.7.3 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → whichever |
| [whichever-macros](https://docs.rs/crate/whichever-macros/0.7.3/source/Cargo.toml) | 0.7.3 | MIT OR Apache-2.0 | WL | WL | WL | WL | acadrust → whichever → whichever-macros |
| [windows](https://docs.rs/crate/windows/0.62.2/source/Cargo.toml) | 0.62.2 | MIT OR Apache-2.0 | – | – | W | W | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → windows |
| [windows-collections](https://docs.rs/crate/windows-collections/0.3.2/source/Cargo.toml) | 0.3.2 | MIT OR Apache-2.0 | – | – | W | W | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → gpu-allocator → windows → windows-collections |
| [windows-core](https://docs.rs/crate/windows-core/0.62.2/source/Cargo.toml) | 0.62.2 | MIT OR Apache-2.0 | – | – | W | W | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → windows-core |
| [windows-future](https://docs.rs/crate/windows-future/0.3.2/source/Cargo.toml) | 0.3.2 | MIT OR Apache-2.0 | – | – | W | W | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → gpu-allocator → windows → windows-future |
| [windows-implement](https://docs.rs/crate/windows-implement/0.60.2/source/Cargo.toml) | 0.60.2 | MIT OR Apache-2.0 | – | – | W | W | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → gpu-allocator → windows → windows-collections → windows-core → windows-implement |
| [windows-interface](https://docs.rs/crate/windows-interface/0.59.3/source/Cargo.toml) | 0.59.3 | MIT OR Apache-2.0 | – | – | W | W | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → gpu-allocator → windows → windows-collections → windows-core → windows-interface |
| [windows-link](https://docs.rs/crate/windows-link/0.2.1/source/Cargo.toml) | 0.2.1 | MIT OR Apache-2.0 | – | W | W | W | acadrust → wgpu → parking_lot → parking_lot_core → windows-link |
| [windows-numerics](https://docs.rs/crate/windows-numerics/0.3.1/source/Cargo.toml) | 0.3.1 | MIT OR Apache-2.0 | – | – | W | W | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → gpu-allocator → windows → windows-numerics |
| [windows-result](https://docs.rs/crate/windows-result/0.4.1/source/Cargo.toml) | 0.4.1 | MIT OR Apache-2.0 | – | – | W | W | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → windows-result |
| [windows-strings](https://docs.rs/crate/windows-strings/0.5.1/source/Cargo.toml) | 0.5.1 | MIT OR Apache-2.0 | – | – | W | W | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → gpu-allocator → windows → windows-collections → windows-core → windows-strings |
| [windows-threading](https://docs.rs/crate/windows-threading/0.2.1/source/Cargo.toml) | 0.2.1 | MIT OR Apache-2.0 | – | – | W | W | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → gpu-allocator → windows → windows-future → windows-threading |
| [wit-bindgen](https://docs.rs/crate/wit-bindgen/0.57.1/source/Cargo.toml) | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | – | – | – | – | opencaddocument → ifccad → jsonschema → getrandom → wasip2 → wit-bindgen |
| [writeable](https://docs.rs/crate/writeable/0.6.4/source/Cargo.toml) | 0.6.4 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → icu_provider → writeable |
| [xml-rs](https://docs.rs/crate/xml-rs/0.8.29/source/Cargo.toml) | 0.8.29 | MIT | – | – | W | W | acadrust → wgpu → wgpu-core → wgpu-core-deps-apple → wgpu-hal → glutin_wgl_sys → gl_generator → xml-rs |
| [yoke](https://docs.rs/crate/yoke/0.8.4/source/Cargo.toml) | 0.8.4 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → icu_provider → yoke |
| [yoke-derive](https://docs.rs/crate/yoke-derive/0.8.4/source/Cargo.toml) | 0.8.4 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → icu_collections → potential_utf → zerovec → yoke → yoke-derive |
| [zerocopy](https://docs.rs/crate/zerocopy/0.8.64/source/Cargo.toml) | 0.8.64 | BSD-2-Clause OR Apache-2.0 OR MIT | – | WL | WL | WL | acadrust → image → tiff → half → zerocopy |
| [zerocopy-derive](https://docs.rs/crate/zerocopy-derive/0.8.64/source/Cargo.toml) | 0.8.64 | BSD-2-Clause OR Apache-2.0 OR MIT | – | – | WL | WL | acadrust → image → tiff → half → zerocopy → zerocopy-derive |
| [zerofrom](https://docs.rs/crate/zerofrom/0.1.8/source/Cargo.toml) | 0.1.8 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → icu_provider → zerofrom |
| [zerofrom-derive](https://docs.rs/crate/zerofrom-derive/0.1.8/source/Cargo.toml) | 0.1.8 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → icu_collections → potential_utf → zerovec → yoke → zerofrom → zerofrom-derive |
| [zerotrie](https://docs.rs/crate/zerotrie/0.2.5/source/Cargo.toml) | 0.2.5 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_properties → zerotrie |
| [zerovec](https://docs.rs/crate/zerovec/0.11.9/source/Cargo.toml) | 0.11.9 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → zerovec |
| [zerovec-derive](https://docs.rs/crate/zerovec-derive/0.11.7/source/Cargo.toml) | 0.11.7 | Unicode-3.0 | – | WL | – | WL | opencaddocument → ifccad → jsonschema → idna → idna_adapter → icu_normalizer → icu_collections → potential_utf → zerovec → zerovec-derive |
| [zmij](https://docs.rs/crate/zmij/1.0.23/source/Cargo.toml) | 1.0.23 | MIT | WL | WL | WL | WL | solidcore-convert → solidcore-record → serde_json → zmij |
| [zune-core](https://docs.rs/crate/zune-core/0.5.3/source/Cargo.toml) | 0.5.3 | MIT OR Apache-2.0 OR Zlib | – | – | WL | WL | acadrust → image → zune-core |
| [zune-jpeg](https://docs.rs/crate/zune-jpeg/0.5.15/source/Cargo.toml) | 0.5.15 | MIT OR Apache-2.0 OR Zlib | – | – | WL | WL | acadrust → image → zune-jpeg |
