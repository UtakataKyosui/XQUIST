use std::io::Result;

fn main() -> Result<()> {
    prost_build::compile_protos(
        &[
            "../proto/xq/object.proto",
            "../proto/xq/actor.proto", 
            "../proto/xq/activity.proto",
        ],
        &["../proto"],
    )?;
    Ok(())
}
