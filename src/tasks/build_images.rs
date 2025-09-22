use bollard::Docker;
use bollard::body_full;
use bollard::query_parameters::BuildImageOptions;
use futures_util::stream::TryStreamExt;
use std::default::Default;
use std::fs::File;
use std::io::Read;
use tar::Builder;

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let images = vec!["python", "ruby", "php", "node", "go", "java", "cpp"];

    build_images(images).await
}

async fn build_images(images: Vec<&'static str>) -> Result<(), Box<dyn std::error::Error>> {
    let docker = Docker::connect_with_socket_defaults()?;

    for name in images {
        println!("📦 Building image for: {name}");

        let build_opts = BuildImageOptions {
            dockerfile: format!("Dockerfile.{name}"),
            t: Some(format!("rusty-cage-{name}-image")),
            rm: true,
            ..Default::default()
        };

        let mut file = File::open(format!("dockerfiles/Dockerfile.{name}"))?;
        let mut contents = Vec::new();
        file.read_to_end(&mut contents)?;

        let mut archive_data = Vec::new();
        {
            let mut tar = Builder::new(&mut archive_data);
            let content = contents;
            let mut header = tar::Header::new_gnu();
            header.set_path(format!("Dockerfile.{name}"))?;
            header.set_size(content.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            tar.append(&header, &content[..])?;
            tar.finish()?;
        }

        let mut build_stream = docker.build_image(build_opts, None, Some(body_full(archive_data.into())));

        while let Some(msg) = build_stream.try_next().await? {
            if let Some(stream) = msg.stream {
                print!("{}", stream);
            } else if let Some(error) = msg.error {
                eprintln!("❌ Error in {name}: {}", error);
            }
        }

        println!("✅ Done: {name}\n");
    }

    Ok(())
}
