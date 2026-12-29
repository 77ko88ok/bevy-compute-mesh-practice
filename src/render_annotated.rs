// render_annotated.rs
// made by Nemotron 3.5 super VL
//
// Bevy 0.20 対応。compute_mesh 例のレンダーワールド側システムを注釈付きで解説したファイルです。
//
// このファイルは `src/render.rs` と同じ階層に配置します。元のファイルを直接編集せず、
// 学習・比較用の参考実装として保持します。
//
// ============================================================================

use bevy_compute_mesh_practice::*;

use crate::SHADER_ASSET_PATH;


// ============================================================================
// ComputeShaderMeshGeneratorPlugin
//
// この例に必要なすべてのシステムとレンダーノードを整理するためのプラグイン。
// レンダーワールド（RenderApp）に対して、コンピュートパイプラインの初期化、
// 処理対象メッシュの準備、コンピュートパスの実行を登録します。
// ============================================================================
pub struct ComputeShaderMeshGeneratorPlugin;

impl Plugin for ComputeShaderMeshGeneratorPlugin {

    fn build(&self, app: &mut App) {

        // レンダーワールド（RenderApp）のサブアプリを取得。
        // 取得できない場合（レンダープラグインが未追加など）は早期リターン。
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app
        // ChunksToProcess リソースをレンダーワールドに初期化。
        // このフレームでコンピュートシェーダー処理が必要なメッシュの AssetId リストを保持。
        .init_resource::<ChunksToProcess>()
        // RenderStartup スケジュールに init_compute_pipeline を登録。
        // アプリ起動時に 1 回だけ実行され、コンピュートパイプラインとバインドグループレイアウトを準備。
        .add_systems(RenderStartup, init_compute_pipeline)
        // Render スケジュールに prepare_chunks を登録。
        // 毎フレーム実行され、GenerateMesh コンポーネントを持つメッシュのうち
        // 未処理のものを ChunksToProcess に蓄積する。
        .add_systems(Render, prepare_chunks)
        // RenderGraph スケジュールに compute_mesh を登録。
        // camera_driver より前に実行され、コンピュートシェーダーでメッシュバッファを埋める。
        // Bevy 0.20 では RenderGraph スケジュール内のセット順序が .chain_weak() に変更されたが、
        // この単一システム登録には直接的な影響はない。
        .add_systems(RenderGraph, compute_mesh.before(camera_driver));        

    }


    fn finish(&self, app: &mut App) {

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app
        .world_mut()
        .resource_mut::<MeshAllocatorSettings>()


        // これにより、mesh allocator meshをコンピュートシェーダー内のストレージバッファーとして使用できる。
        // つまり、このメッシュスラブからコンピュートシェーダーを書くことができる。
        // BufferUsages::STORAGE を設定することで、ストレージバッファとして GPU から読み書き可能になる。
        .extra_buffer_usages = BufferUsages::STORAGE;

    }

}

// コンピュートシェーダーで満たされる空メッシュをハンドルする
// #[derive(Component, ExtractComponent, Clone)] により：
// - Component: ECS コンポーネントとして登録
// - ExtractComponent: メインワールドからレンダーワールドへ抽出可能にする
// - Clone: ハンドルのクローンを許可
// #[extract_app(RenderApp)] は Bevy 0.20 で導入され、抽出先ワールドを明示的に指定する。
// これにより ExtractComponentPlugin::<GenerateMesh>::default() が正しく動作する。
#[derive(Component, ExtractComponent, Clone)]
#[extract_app(RenderApp)]
pub struct GenerateMesh(pub Handle<Mesh>);

// フィールドを pub にすることで、world.rs など他のモジュールから
// `GenerateMesh(handle.clone())` というコンストラクタ呼び出しが可能になる。
// タプル構造体のフィールドはデフォルトで非公開（private）なので、pub が必須。

// レンダーワールド
// 地形やボクセルなどでチャンク生成するのが本来の使用法
// ChunksToProcess はレンダーワールド専用リソース。
#[derive(Resource, Default)]
struct ChunksToProcess(Vec<AssetId<Mesh>>);

// ============================================================================
// prepare_chunks システム
//
// Render スケジュールで毎フレーム実行。
// GenerateMesh コンポーネントを持つエンティティを走査し、未処理のメッシュの
// AssetId を ChunksToProcess に蓄積する。これにより、各メッシュに対して
// コンピュートシェーダーによるメッシュ生成を 1 回だけ実行する。
// ============================================================================
pub fn prepare_chunks(

    // GenerateMesh コンポーネントを持つエンティティに対するクエリ（不変参照）。
    meshes_to_generate: Query<&GenerateMesh>,

    // 今回のフレームで処理すべきメッシュ ID リストを保持するミュータブルリソース。
    mut chunks: ResMut<ChunksToProcess>,

    // パイプラインキャッシュ。コンピュートパイプラインの準備完了を確認。
    pipeline_cache: Res<PipelineCache>,

    // コンピュートパイプラインリソース（init_compute_pipeline で挿入済み）。
    pipeline: Res<ComputePipeline>,

    // 処理済み AssetId を保持するローカル状態。
    // Local<T> はシステム呼び出し間で値を保持し、毎フレーム自動リセットされない。
    // ここでは HashSet を使い、2 回以上処理しないようにする。
    mut processed: Local<HashSet<AssetId<Mesh>>>,


) {
    // コンピュートパイプラインが準備完了していない場合、メッシュを処理しない。
    // パイプラインが準備できていない段階で AssetId をキャッシュすると、
    // 後でパイプラインが準備できたときに処理漏れが発生するため。
    if pipeline_cache.get_compute_pipeline(pipeline.pipeline).is_some() {

        // Handle<Mesh> から AssetId を取得。
        // 後に mesh_allocator から関連バッファーを取得するのに使う。
        let chunk_data: Vec<AssetId<Mesh>> 
            = meshes_to_generate.iter().filter_map(
                |gmesh| {
                    let id = gmesh.0.id();
                    // processed に含まれていない ID のみを抽出（未処理のみ）。
                    processed.contains(&id).not().then_some(id)
                }
            )
            .collect();

        // メッシュをキャッシュ：処理済みとして記録し、重複処理を防ぐ。
        for id in &chunk_data {
            processed.insert(*id);
        }

        chunks.0 = chunk_data;

    }

}


// コンピュートパイプラインのレイアウトとパイプライン ID を保持するリソース。
#[derive(Resource)]
struct ComputePipeline {
    layout: BindGroupLayoutDescriptor,
    pipeline: CachedComputePipelineId,
}

// コンピュートパイプラインを初期化するシステム。
// RenderStartup スケジュールで 1 回だけ実行される。
fn init_compute_pipeline(
    
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    pipeline_cache: Res<PipelineCache>,
    
) {
    // バインドグループレイアウト記述子を作成。
    // コンピュートシェーダーに渡すデータのバインディング順序と種類を定義。
    let layout = BindGroupLayoutDescriptor::new(

        "",

        &BindGroupLayoutEntries::sequential(

            ShaderStages::COMPUTE,

            (
                // ユニフォームバッファ：オフセットデータ（頂点・インデックス範囲）
                uniform_buffer::<DataRanges>(false),
                // ストレージバッファ：頂点データ（コンピュートシェーダーから書き込み可能）
                storage_buffer::<Vec<f32>>(false),
                // ストレージバッファ：インデックスデータ（コンピュートシェーダーから書き込み可能）
                storage_buffer::<Vec<u32>>(false),

            )
        )
    );

    // アセットサーバーから WESL シェーダーを読み込み。
    // Bevy 0.20 ではシェーダーは WESL 形式（.wesl）で記述。
    let shader = asset_server.load(SHADER_ASSET_PATH);

    // コンピュートパイプラインをキューに登録（非同期に準備される）。
    let pipeline = pipeline_cache.queue_compute_pipeline(        
        ComputePipelineDescriptor {

            label: Some("Mesh generation compute shader".into()),

            layout: vec![layout.clone()],

            shader: shader.clone(),

            ..default()

        }
    );

    // パイプライン情報をリソースとして挿入。prepare_chunks と compute_mesh で使用。
    commands.insert_resource(
        ComputePipeline {
            layout,
            pipeline,
        }
    );

}

// 頂点/インデックス Mesh_allocator バッファ スラブの頂点とインデックスのオフセットを保持するユニフォーム。
// #[derive(ShaderType)] により、シェーダー側とレイアウトが一致するよう
// 同期された Rust 構造体となる。
#[derive(ShaderType)]
struct DataRanges {

    vertex_start: u32,
    vertex_end: u32,
    index_start: u32,
    index_end: u32,

}

// ============================================================================
// compute_mesh システム
//
// RenderGraph スケジュールで実行（camera_driver より前）。
// ChunksToProcess に蓄積された各メッシュ ID に対して、コンピュートシェーダーを
// ディスパッチし、メッシュバッファを GPU 側で埋める。
// ============================================================================
fn compute_mesh(

    // レンダーコンテキスト。コマンドエンコーダやレンダーデバイスを取得するために使用。
    mut render_context: RenderContext,
    // 今回処理すべきメッシュ ID リスト。
    chunks: Res<ChunksToProcess>,
    // メッシュアロケータ。GPU 側のメッシュバッファスラブを管理。
    mesh_allocator: Res<MeshAllocator>,
    // パイプラインキャッシュ。コンピュートパイプラインとバインドグループレイアウトを取得。
    pipeline_cache: Res<PipelineCache>,
    // コンピュートパイプラインリソース。
    pipeline: Res<ComputePipeline>,
    // レンダーキュー。バッファ書き込み時に使用。
    render_queue: Res<RenderQueue>

) {
    // パイプラインが準備完了していなければ早期リターン。
    let Some(init_pipeline) = pipeline_cache.get_compute_pipeline(
        pipeline.pipeline
    ) else {
        return;
    };

    // ChunksToProcess に蓄積された各メッシュ ID に対してコンピュートシェーダーを実行。
    for mesh_id in &chunks.0 {
        
        info!(?mesh_id, "processing mesh");

        // Mesh_allocator はメッシュのスラブを保持するため、ここで取得するバッファーには、
        // 要求しているメッシュ以外のデータも含めることができる。そのため、範囲フィールドが存在する。
        // これらのバッファ内の範囲外のデータには「触れないでください」。

        // 指定メッシュの頂点バッファスライスを取得。
        let vertex_buffer_slice = mesh_allocator.mesh_vertex_slice(mesh_id).unwrap();

        // 指定メッシュのインデックスバッファスライスを取得。
        let index_buffer_slice = mesh_allocator.mesh_index_slice(mesh_id).unwrap();

        // 頂点・インデックスの範囲を DataRanges ユニフォームとして構築。
        let first = DataRanges {

            // 頂点ごとに 8 つの頂点データ値 (pos, normal, uv) があり、
            // vertex_buffer_slice.range.start はそのすべてのデータを含む「頂点要素」内にあるため、
            // 各インデックスはシェーダー コードにとって 8 つのインデックスの価値があります。
            // ただし、各頂点インデックスは単一の値であるため、頂点インデックスのインデックスは
            // その値とまったく同じになります。
            vertex_start: vertex_buffer_slice.range.start * 8,
            vertex_end: vertex_buffer_slice.range.end * 8,
            index_start: index_buffer_slice.range.start,
            index_end: index_buffer_slice.range.end,

        };

        // ユニフォームバッファを構築し、GPU に書き込む。
        let mut uniforms = UniformBuffer::from(first);

        uniforms.write_buffer(
            render_context.render_device(),
            &render_queue,
        );
        
        // 完全な Mesh_allocator スラブと、頂点バッファとインデックス バッファの最初の
        // インデックスオフセットをバインドグループとして渡す。
        let bind_group = render_context.render_device().create_bind_group(

            None,
            &pipeline_cache.get_bind_group_layout(&pipeline.layout),
            &BindGroupEntries::sequential(
                (
                    &uniforms,
                    vertex_buffer_slice.buffer.as_entire_buffer_binding(),
                    index_buffer_slice.buffer.as_entire_buffer_binding(),
                )
            )
        );

        // コンピュートパスを開始。
        let mut pass = render_context
                        .command_encoder()
                        .begin_compute_pass(
                            &ComputePassDescriptor{

                                label: Some("Mesh generation compute pass"),

                                ..default()

                            }
                        );

        pass.push_debug_group("compute_mesh");

        pass.set_bind_group(0, &bind_group, &[]);

        pass.set_pipeline(init_pipeline);

        // ここでは 1,1,1 ワークグループのみをディスパッチしますが、実際のコンピューティング
        // シェーダーはより多くのより大きなサイズのワークグループを活用します。
        pass.dispatch_workgroups(1, 1, 1);

        pass.pop_debug_group();   

    }

}

// ============================================================================
// 補足: Bevy 0.20 における主なAPIと役割
// ============================================================================
//
// - `Plugin` / `App::get_sub_app_mut(RenderApp)` (bevy::app / bevy_render):
//   プラグインタイレード。`get_sub_app_mut(RenderApp)` でレンダーワールド（サブアプリ）
//   にアクセスし、レンダー専用のリソースやシステムを登録する。
// - `RenderStartup` / `Render` / `RenderGraph` スケジュール (bevy_render):
//   レンダーワールドで実行されるスケジュール。RenderStartup は初期化（1 回）、
//   Render は毎フレーム、RenderGraph はレンダーグラフ実行前にシステムを配置。
// - `ExtractComponent` / `#[extract_app(RenderApp)]` (bevy_render::extract_component):
//   Bevy 0.20 で導入。コンポーネントをメインワールドからレンダーワールドへ抽出。
//   抽出先ワールドを `#[extract_app(RenderApp)]` で明示指定する必要がある。
// - `MeshAllocator` / `MeshAllocatorSettings` (bevy_render::mesh::allocator):
//   GPU 側メッシュバッファを管理。`extra_buffer_usages = BufferUsages::STORAGE` により
//   コンピュートシェーダーからストレージバッファとしてアクセス可能。
// - `BindGroupLayoutDescriptor` / `BindGroupLayoutEntries` (bevy_render::render_resource):
//   コンピュートシェーダーのバインドグループレイアウトを記述。
//   `uniform_buffer::<T>(readonly)` / `storage_buffer::<T>(readonly)` でバインディング種類を指定。
// - `ComputePipelineDescriptor` / `PipelineCache` / `CachedComputePipelineId`:
//   コンピュートパイプラインを記述・管理。`queue_compute_pipeline` で非同期に準備。
// - `UniformBuffer` (bevy_render::render_resource):
//   シェーダーに渡すユニフォームデータを GPU に書き込むバッファ。
// - `RenderContext` / `RenderQueue` (bevy_render::renderer):
//   コマンドエンコーダを取得し、GPU にコマンドを送信。
// - `ComputePassDescriptor` / `dispatch_workgroups`:
//   コンピュートパスを開始し、シェーダーをディスパッチ。
// - `ShaderType` (bevy_render::render_resource):
//   シェーダー側構造体とレイアウトを一致させるための派生マクロ。
//
// ============================================================================
