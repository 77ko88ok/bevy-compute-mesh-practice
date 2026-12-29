// ============================================================================
// assets/shaders/compute_mesh_annotated.wesl
// made for learning Bevy 0.20 compute_mesh example
//
// Bevy 0.20 対応。WESL (WebGPU ES-like Language) コンピュートシェーダー
// `compute_mesh.wesl` を、BevyのRust側APIとの関連を詳しく解説した
// 注釈付きファイルです。
//
// このファイルは既存の `compute_mesh.wesl` と同一のシェーダー処理（動作）を持ちます。
// コメント量を増やし、「WESLのどの構文が、Rust側のどのBevy API／マクロに対応するか」を
// 重点的に解説しています。
//
// ビルドには `src/render_annotated.rs` 内の `SHADER_ASSET_PATH` で参照される
// ため、実際に使用する場合はそちらのパスをこのファイルに差し替えて
// ください。元の `.wesl` はそのまま残し、比較・参照用として保持します。
//
// 関連ドキュメント:
//   - docs/doc-md/wesl/wesl.md              (WESL の概要・インポート・パッケージ)
//   - docs/doc-md/bevy_shader/shader.md     (bevy_shader::Shader, ShaderRef 等)
//   - src/render_annotated.rs               (DataRings, ComputePipeline, bind_group 定義)
// ============================================================================

// ----------------------------------------------------------------------------
// 1. コンピュートシェーダー用のユニフォーム構造体 (DataRanges)
// ----------------------------------------------------------------------------
//
// Rust側 `src/render_annotated.rs` で定義されている `DataRanges` 構造体と
// 対応します。`#[derive(ShaderType)]` をつけることで、WESL側の構造体と
// メモリレイアウトが一致するよう同期されます。
//
// Rust側:
//   #[derive(ShaderType)]
//   struct DataRanges {
//       vertex_start: u32,
//       vertex_end: u32,
//       index_start: u32,
//       index_end: u32,
//   }
//
// WESL側ではこの構造体をバインドグループのユニフォームバッファとして
// 宣言し、コンピュートシェーダーから頂点・インデックスのオフセット
// 範囲を参照します。
struct DataRanges {
    // vertex_data ストレージバッファ内の、このメッシュの頂点データの
    // 開始オフセット（u32）。mesh_allocator から取得した
    // vertex_buffer_slice.range.start * 8 に対応。
    vertex_start: u32,
    // vertex_data ストレージバッファ内の、このメッシュの頂点データの
    // 終了オフセット（u32）。
    vertex_end: u32,
    // index_data ストレージバッファ内の、このメッシュのインデックスデータの
    // 開始オフセット（u32）。
    index_start: u32,
    // index_data ストレージバッファ内の、このメッシュのインデックスデータの
    // 終了オフセット（u32）。
    index_end: u32,
}

// ----------------------------------------------------------------------------
// 2. バインドグループ 0 の宣言 (group 0)
// ----------------------------------------------------------------------------
//
// Bevy 側 `src/render_annotated.rs` の `init_compute_pipeline` で
// `BindGroupLayoutEntries::sequential` により、コンピュートシェーダー用の
// バインドグループレイアウトが定義されています。WESL側ではこれを
// `@group(0) @binding(N)` で宣言します。
//
// 対応関係:
//   Rust側: uniform_buffer::<DataRanges>(false)
//     → WESL側: @group(0) @binding(0) var<uniform> data_range: DataRanges;
//
//   Rust側: storage_buffer::<Vec<f32>>(false)
//     → WESL側: @group(0) @binding(1) var<storage, read_write> vertex_data: array<f32>;
//
//   Rust側: storage_buffer::<Vec<u32>>(false)
//     → WESL側: @group(0) @binding(2) var<storage, read_write> index_data: array<u32>;
//
// ※ Rust側の `false` は「読み取り専用ではない（可変）」を意味し、
//   WESL側の `<storage, read_write>`（読み書き可能ストレージバッファ）に対応。

// --- バインドスロット 0: ユニフォームバッファ (オフセット情報) ---
//
// @group(0) @binding(0) var<uniform> data_range: DataRanges;
//   → バインドグループ 0、スロット 0 にユニフォームバッファをバインド。
//   → `var<uniform>` はシェーダーから読み取り専用のユニフォームバッファ。
//   → Rust側 `UniformBuffer::from(first)` で書き込まれた `DataRanges` 値が
//     このバッファに格納され、シェーダーから `data_range.vertex_start` 等で
//     参照可能。
@group(0) @binding(0) var<uniform> data_range: DataRanges;

// --- バインドスロット 1: ストレージバッファ (頂点データ, 読み書き) ---
//
// @group(0) @binding(1) var<storage, read_write> vertex_data: array<f32>;
//   → バインドグループ 0、スロット 1 に頂点データ用のストレージバッファをバインド。
//   → `var<storage, read_write>` は GPU から読み書き可能なストレージバッファ。
//   → `array<f32>` は頂点属性 (pos.x, pos.y, pos.z, normal.x, normal.y, normal.z,
//     uv.x, uv.y) を連続して格納した f32 配列。
//   → Rust側 `storage_buffer::<Vec<f32>>(false)` と対応。
//   → mesh_allocator から取得した頂点バッファスライスの実体がここにバインドされる。
@group(0) @binding(1) var<storage, read_write> vertex_data: array<f32>;

// --- バインドスロット 2: ストレージバッファ (インデックスデータ, 読み書き) ---
//
// @group(0) @binding(2) var<storage, read_write> index_data: array<u32>;
//   → バインドグループ 0、スロット 2 にインデックスデータ用のストレージバッファをバインド。
//   → `array<u32>` は三角形のインデックスを u32 で格納した配列。
//   → Rust側 `storage_buffer::<Vec<u32>>(false)` と対応。
//   → mesh_allocator から取得したインデックスバッファスライスの実体がここにバインドされる。
@group(0) @binding(2) var<storage, read_write> index_data: array<u32>;

// ----------------------------------------------------------------------------
// 3. コンピュートシェーダーエントリポイント (main)
// ----------------------------------------------------------------------------
//
// `@compute` 属性は、この関数が「コンピュートシェーダー」のエントリポイント
// であることを宣言します。これは Rust側の `ComputePipelineDescriptor` で
// キューされたコンピュートパイプラインのシェーダーとして組み込まれます。
//
// `@workgroup_size(1)`
//   → ワークグループサイズを (1, 1, 1) に指定。これは Rust側の
//     `pass.dispatch_workgroups(1, 1, 1)` と対応します。
//   → 実際のコンピュートシェーダーでは、より多くのスレッドを並列処理するため
//     ワークグループサイズを大きくするのが一般的です。
//
// `main(@builtin(global_invocation_id) global_id: vec3<u32>)`
//   → コンピュートシェーダーのメイン関数。`global_invocation_id` ビルトイン変数により、
//     現在実行中のインボケーションのグローバルIDを取得できます。
//   → 本サンプルではハードコードされたキューブデータを書き込むため、
//     `global_id` は実際には使用されません。
//
// パイプラインの流れ:
//   Rust側 `init_compute_pipeline` → `pipeline_cache.queue_compute_pipeline(...)`
//     → WESLシェーダー読み込み → コンピュートパイプライン準備
//   Rust側 `compute_mesh` → `pass.set_pipeline(init_pipeline)`
//     → `pass.dispatch_workgroups(1, 1, 1)` → この `@compute` 関数が実行される
@compute @workgroup_size(1)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    // ------------------------------------------------------------------------
    // 4. 頂点データの書き込みループ
    // ------------------------------------------------------------------------
    //
    // このループでは、ハードコードされた `vertices` 配列のデータを
    // `vertex_data` ストレージバッファに書き込みます。
    //
    // `for (var i = 0u; i < 192; i++)`
    //   → `vertices` 配列の要素数は 24 頂点 × 8 成分 (xyz + normal.xyz + uv.xy) =
    //     192 個の f32 値。192 回繰り返してすべて書き込む。
    //   → WGSL では `arrayLength` が const 配列に対して機能しないため、
    //     固定値 192 を使用しているとのコメントが元ファイルにある。
    //
    // `vertex_data[i + data_range.vertex_start] = vertices[i];`
    //   → `data_range.vertex_start` は mesh_allocator から取得したこのメッシュの
    //     頂点バッファ開始オフセット（Rust側 `vertex_buffer_slice.range.start * 8`）。
    //   → このオフセットから順に書き込むことで、メッシュアロケータのスラブ内の
    //     他メッシュのデータを上書きしないようにする。
    //   → 書き込み範囲を超えると別メッシュのデータを破壊するため注意が必要。
    for (var i = 0u; i < 192; i++) {
        vertex_data[i + data_range.vertex_start] = vertices[i];
    }

    // ------------------------------------------------------------------------
    // 5. インデックスデータの書き込みループ
    // ------------------------------------------------------------------------
    //
    // ハードコードされた `indices` 配列のデータを `index_data` ストレージ
    // バッファに書き込みます。
    //
    // `for (var i = 0u; i < 36; i++)`
    //   → `indices` 配列の要素数は 36 (6 面 × 2 三角形 × 3 インデックス)。
    //
    // `index_data[i + data_range.index_start] = u32(indices[i]);`
    //   → `data_range.index_start` は mesh_allocator から取得したこのメッシュの
    //     インデックスバッファ開始オフセット（Rust側
    //     `index_buffer_slice.range.start`）。
    //   → `u32(indices[i])` はインデックス値を u32 型として明示的にキャスト。
    for (var i = 0u; i < 36; i++) {
        index_data[i + data_range.index_start] = u32(indices[i]);
    }
}

// ----------------------------------------------------------------------------
// 6. ハードコードされたキューブメッシュデータ
// ----------------------------------------------------------------------------
//
// このシェーダーでは、コンピュートシェーダーが生成するメッシュデータを
// コード内に直接ハードコードしています。実際のユースケース（地形生成、
// ボクセルチャンクなど）では、ここでプロシージャルに頂点・インデックスを
// 計算して書き込みます。
//
// `half_size` / `min` / `max`
//   → キューブの半分サイズ (1.5) と、最小・最大コーナー座標。
//     `min = -1.5, max = 1.5` で辺長 3.0 のキューブ。
//
// `vertices` 配列
//   → 各頂点について「xyz(3) + normal.xyz(3) + uv.xy(2) = 8 f32 値」の並び。
//     24 頂点 × 8 = 192 f32 値。
//     面ごとに法線方向を固定し、UV座標も設定。
//
// `indices` 配列
//   → 各面を 2 つの三角形 (6 インデックス) で構成。6 面 × 6 = 36 インデックス。
//     インデックスは `vertices` 配列の中の頂点インデックス（0〜23）を参照。

// half the size of the cube
const half_size = vec3(1.5);
const min = -half_size;
const max = half_size;

// Suppose Y-up right hand, and camera look from +Z to -Z
const vertices = array(
    // xyz, normal.xyz, uv.xy
    // Front
    min.x, min.y, max.z, 0.0, 0.0, 1.0, 0.0, 0.0,
    max.x, min.y, max.z, 0.0, 0.0, 1.0, 1.0, 0.0,
    max.x, max.y, max.z, 0.0, 0.0, 1.0, 1.0, 1.0,
    min.x, max.y, max.z, 0.0, 0.0, 1.0, 0.0, 1.0,
    // Back
    min.x, max.y, min.z, 0.0, 0.0, -1.0, 1.0, 0.0,
    max.x, max.y, min.z, 0.0, 0.0, -1.0, 0.0, 0.0,
    max.x, min.y, min.z, 0.0, 0.0, -1.0, 0.0, 1.0,
    min.x, min.y, min.z, 0.0, 0.0, -1.0, 1.0, 1.0,
    // Right
    max.x, min.y, min.z, 1.0, 0.0, 0.0, 0.0, 0.0,
    max.x, max.y, min.z, 1.0, 0.0, 0.0, 1.0, 0.0,
    max.x, max.y, max.z, 1.0, 0.0, 0.0, 1.0, 1.0,
    max.x, min.y, max.z, 1.0, 0.0, 0.0, 0.0, 1.0,
    // Left
    min.x, min.y, max.z, -1.0, 0.0, 0.0, 1.0, 0.0,
    min.x, max.y, max.z, -1.0, 0.0, 0.0, 0.0, 0.0,
    min.x, max.y, min.z, -1.0, 0.0, 0.0, 0.0, 1.0,
    min.x, min.y, min.z, -1.0, 0.0, 0.0, 1.0, 1.0,
    // Top
    max.x, max.y, min.z, 0.0, 1.0, 0.0, 1.0, 0.0,
    min.x, max.y, min.z, 0.0, 1.0, 0.0, 0.0, 0.0,
    min.x, max.y, max.z, 0.0, 1.0, 0.0, 0.0, 1.0,
    max.x, max.y, max.z, 0.0, 1.0, 0.0, 1.0, 1.0,
    // Bottom
    max.x, min.y, max.z, 0.0, -1.0, 0.0, 0.0, 0.0,
    min.x, min.y, max.z, 0.0, -1.0, 0.0, 1.0, 0.0,
    min.x, min.y, min.z, 0.0, -1.0, 0.0, 1.0, 1.0,
    max.x, min.y, min.z, 0.0, -1.0, 0.0, 0.0, 1.0
);

const indices = array(
    0, 1, 2, 2, 3, 0, // front
    4, 5, 6, 6, 7, 4, // back
    8, 9, 10, 10, 11, 8, // right
    12, 13, 14, 14, 15, 12, // left
    16, 17, 18, 18, 19, 16, // top
    20, 21, 22, 22, 23, 20, // bottom
);

// ============================================================================
// 補足: Rust側との対応表 (compute_mesh.wesl)
// ============================================================================
//
// Rust側 (src/render_annotated.rs)                      WESL側 (本ファイル)
// -------------------------------------------------- ------------------------
// #[derive(ShaderType)] struct DataRanges {...}         struct DataRanges {...}
// uniform_buffer::<DataRanges>(false)                   @group(0) @binding(0) var<uniform> data_range: DataRanges;
// storage_buffer::<Vec<f32>>(false)                     @group(0) @binding(1) var<storage, read_write> vertex_data: array<f32>;
// storage_buffer::<Vec<u32>>(false)                     @group(0) @binding(2) var<storage, read_write> index_data: array<u32>;
// ComputePipelineDescriptor                            @compute @workgroup_size(1) fn main(...)
// pass.dispatch_workgroups(1, 1, 1)                     @workgroup_size(1)
// UniformBuffer::from(first) / write_buffer             data_range (uniform バッファに書き込まれる)
// mesh_allocator.mesh_vertex_slice / mesh_index_slice   vertex_data / index_data (ストレージバッファとしてバインド)
// SHADER_ASSET_PATH ("shaders/compute_mesh.wesl")       ファイル本体
//
// コンパイルパイプライン:
//   WESL ソース → (wesl コンパイラ) → WGSL → (naga) → wgpu シェーダーモジュール
//   → Bevy の ComputePipeline に組み込まれ、compute_mesh システムで
//     pass.set_pipeline + pass.dispatch_workgroups により実行される。
// ============================================================================
