use bevy_compute_mesh_practice::*;

use crate::SHADER_ASSET_PATH;


// この例に必要なすべてのシステムとレンダーノードを整理するためのプラグイン

pub struct ComputeShaderMeshGeneratorPlugin;

impl Plugin for ComputeShaderMeshGeneratorPlugin {

    fn build(&self, app: &mut App) {

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app
        .init_resource::<ChunksToProcess>()
        .add_systems(RenderStartup, init_compute_pipeline)
        .add_systems(Render, prepare_chunks)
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
        .extra_buffer_usages = BufferUsages::STORAGE;

    }

}

// コンピュートシェーダーで満たされる空メッシュをハンドルする
#[derive(Component, ExtractComponent, Clone)]
#[extract_app(RenderApp)]
pub struct GenerateMesh(pub Handle<Mesh>);

// レンダーワールド
// 地形やボクセルなどでチャンク生成するのが本来の使用法
#[derive(Resource, Default)]
struct ChunksToProcess(Vec<AssetId<Mesh>>);

fn prepare_chunks(

    meshes_to_generate: Query<&GenerateMesh>,

    mut chunks: ResMut<ChunksToProcess>,

    pipeline_cache: Res<PipelineCache>,

    pipeline: Res<ComputePipeline>,

    mut processed: Local<HashSet<AssetId<Mesh>>>,

    // `processed`は`HashSet`で、処理された`AssetId`を含む。
    // 処理された`AssetId`を除くために、使用する
    // それぞれの`GeneratedMesh`によって、メッシュを毎フレーム呼び出すのではなく、
    // コンピュートシェーダーでメッシュ生成を処理する

) {
    if pipeline_cache.get_compute_pipeline(pipeline.pipeline).is_some() {

        // Handle<Mesh>からAssetIdを取得
        // 後にmesh_allocatorから関連バッファーを取得するのに使う

        let chunk_data: Vec<AssetId<Mesh>> 
            = meshes_to_generate.iter().filter_map(
                |gmesh| {
                    let id = gmesh.0.id();
                    processed.contains(&id).not().then_some(id)
                }
            )
            .collect();

        // メッシュをキャッシュ
        for id in &chunk_data {
            processed.insert(*id);
        }

        chunks.0 = chunk_data;

    }

}


#[derive(Resource)]
struct ComputePipeline {
    layout: BindGroupLayoutDescriptor,
    pipeline: CachedComputePipelineId,
}

fn init_compute_pipeline(
    
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    pipeline_cache: Res<PipelineCache>,
    
) {
    let layout = BindGroupLayoutDescriptor::new(

        "",

        &BindGroupLayoutEntries::sequential(

            ShaderStages::COMPUTE,

            (
                uniform_buffer::<DataRanges>(false), // offsets
                storage_buffer::<Vec<f32>>(false), // vertices
                storage_buffer::<Vec<u32>>(false), // indices

            )
        )
    );

    let shader = asset_server.load(SHADER_ASSET_PATH);

    let pipeline = pipeline_cache.queue_compute_pipeline(        
        ComputePipelineDescriptor {

            label: Some("Mesh generation compute shader".into()),

            layout: vec![layout.clone()],

            shader: shader.clone(),

            ..default()

        }
    );

    commands.insert_resource(
        ComputePipeline {
            layout,
            pipeline,
        }
    );

}

// 頂点/インデックス Mesh_allocator バッファ スラブの頂点とインデックスのオフセットを保持するユニフォーム
#[derive(ShaderType)]
struct DataRanges {

    vertex_start: u32,
    vertex_end: u32,
    index_start: u32,
    index_end: u32,

}

fn compute_mesh(

    mut render_context: RenderContext,
    chunks: Res<ChunksToProcess>,
    mesh_allocator: Res<MeshAllocator>,
    pipeline_cache: Res<PipelineCache>,
    pipeline: Res<ComputePipeline>,
    render_queue: Res<RenderQueue>

) {
    let Some(init_pipeline) = pipeline_cache.get_compute_pipeline(
        pipeline.pipeline
    ) else {
        return;
    };

    for mesh_id in &chunks.0 {
        
        info!(?mesh_id, "processing mesh");

        // Mesh_allocator はメッシュのスラブを保持するため、ここで取得するバッファーには、要求しているメッシュ以外のデータも含めることができます。そのため、範囲フィールドが存在します。これらのバッファ内の範囲外のデータには「触れないでください」。

        let vertex_buffer_slice = mesh_allocator.mesh_vertex_slice(mesh_id).unwrap();

        let index_buffer_slice = mesh_allocator.mesh_index_slice(mesh_id).unwrap();

        let first = DataRanges {

            // 頂点ごとに 8 つの頂点データ値 (pos、normal、uv) があり、vertex_buffer_slice.range.start はそのすべてのデータを含む「頂点要素」内にあるため、各インデックスはシェーダー コードにとって 8 つのインデックスの価値があります。
            // ただし、各頂点インデックスは単一の値であるため、頂点インデックスのインデックスはその値とまったく同じになります。

            vertex_start: vertex_buffer_slice.range.start * 8,
            vertex_end: vertex_buffer_slice.range.end * 8,
            index_start: index_buffer_slice.range.start,
            index_end: index_buffer_slice.range.end,

        };

        let mut uniforms = UniformBuffer::from(first);

        uniforms.write_buffer(
            render_context.render_device(),
            &render_queue,
        );
        
        // 完全な Mesh_allocator スラブと、頂点バッファーとインデックス バッファーの最初のインデックス オフセットを渡します。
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

        // ここでは 1,1,1 ワークグループのみをディスパッチしますが、実際のコンピューティング シェーダーはより多くのより大きなサイズのワークグループを活用します。
        pass.dispatch_workgroups(1, 1, 1);

        pass.pop_debug_group();   

    }

}