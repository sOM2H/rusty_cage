use bollard::container::LogOutput;
use bollard::Docker;
use std::default::Default;
use bollard::query_parameters::{
    CreateContainerOptionsBuilder, RemoveContainerOptions,
    StartContainerOptionsBuilder, UploadToContainerOptionsBuilder
};
use bollard::models::ContainerCreateBody;
use bollard::exec::{CreateExecOptions, CreateExecResults, StartExecOptions};
use tar::Builder;
use bollard::body_full;
use bollard::exec::StartExecResults;
use futures_util::stream::TryStreamExt;
use tokio::io::AsyncWriteExt;

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {

    let tests = vec!(
        ("5 5\n", "10"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("5 5\n", "10"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("5 5\n", "10"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("5 5\n", "10"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("5 5\n", "10"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("5 5\n", "10"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("7 8\n", "15"),
        ("1 2\n", "3"),
        ("1 2\n", "3"),
        ("7 8\n", "15")
    );

    let container_name = "my_container";
    let image = "rusty-cage-cpp-image";
    let compile_command = vec!["g++", "main.cpp"];
    let run_command = vec!["./a.out"];

    let code = r#"
#include <iostream>

int main() {
    int a, b;
    std::cin >> a >> b;
    std::cout << (a + b) << std::endl;
    return 0;
}
"#;


    let docker = connect_to_docker().await?;

    create_container(&docker, container_name, image).await?;
    start_container(&docker, container_name).await?;
    upload_code(&docker, container_name, code).await?;

    let exec  = create_exec(&docker, container_name, compile_command.clone()).await?;
    let _output = start_exec(&docker, &exec.id, "").await?;
    println!("Compiled");

    let mut index = 1;
    for (input, expected) in &tests {
        let exec  = create_exec(&docker, container_name, run_command.clone()).await?;
        let output = start_exec(&docker, &exec.id, input).await?;

        if output.trim() == *expected {
            println!("✅ Test #{} passed", index);
        } else {
            println!("❌ Test #{} failed (expected: '{}', got: '{}')", index, expected, output.trim());
        }

        index += 1;
    }

    delete_container(&docker, container_name).await?;
  
    Ok(())
}

async fn connect_to_docker() -> Result<Docker, Box<dyn std::error::Error>> {
    let result = Docker::connect_with_socket_defaults();

    match result {
        Ok(docker) => {
            println!("✅ Connected to docker");
            Ok(docker)
        }
        Err(err) => {
            eprintln!("❌ Something went wrong: {:?}", err);
            Err(Box::new(err))
        }
    }
}

async fn start_container(docker: &Docker, container_name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let start_options = StartContainerOptionsBuilder::new().build();

    let result = docker.start_container(container_name, Some(start_options)).await;

    match result {
        Ok(_) => {
            println!("✅ Container has benn started");
            Ok(())
        }
        Err(err) => {
            eprintln!("❌ Something went wrong: {:?}", err);
            Err(Box::new(err))
        }
    }
}

async fn create_container(docker: &Docker, container_name: &str, image: &str) -> Result<(), Box<dyn std::error::Error>> {
    let options = CreateContainerOptionsBuilder::new()
        .name(container_name)
        .build();

    let config = ContainerCreateBody {
        image: Some(image.to_owned()),
        cmd: Some(vec!["tail".to_owned(), "-f".to_owned(), "/dev/null".to_owned()]),
        ..Default::default()
    };

    let result = docker.create_container(Some(options), config).await;
    match result {
        Ok(_) => {
            println!("✅ Container has been created");
            Ok(())
        }
        Err(err) => {
            eprintln!("❌ Something went wrong: {:?}", err);
            Err(Box::new(err))
        }
    }
}

async fn create_exec(docker: &Docker, container_name: &str, command: Vec<&str>) -> Result<CreateExecResults, Box<dyn std::error::Error>> {
    let config = CreateExecOptions {
        cmd: Some(command),
        attach_stdout: Some(true),
        attach_stderr: Some(true),
        attach_stdin: Some(true),
        ..Default::default()
    };

    let result = docker.create_exec(container_name, config).await;

    match result {
        Ok(res) => {
            // println!("✅ Exec has been created: {:?}", res);
            Ok(res)
        }
        Err(err) => {
            eprintln!("❌ Something went wrong: {:?}", err);
            Err(Box::new(err))
        }
    }
}

async fn start_exec(
    docker: &Docker,
    exec_id: &str,
    input_text: &str
) -> Result<String, Box<dyn std::error::Error>> {
    let output_stream = docker.start_exec(exec_id, None::<StartExecOptions>).await?;

    let mut stdin = String::new();
    let mut stdout = String::new();
    let mut stderr = String::new();
    let mut console=  String::new();


    match output_stream {
        StartExecResults::Attached {
            mut output,
            mut input
        } => {
            input.write_all(input_text.as_bytes()).await?;
            input.flush().await?;

            while let Some(msg) = output.try_next().await? {
                match msg {
                    LogOutput::StdOut { message } => {
                        stdout.push_str(&String::from_utf8_lossy(&message));
                    },
                    LogOutput::StdErr { message } => {
                        stderr.push_str(&String::from_utf8_lossy(&message));
                    },
                    LogOutput::StdIn { message } => {
                        stdin.push_str(&String::from_utf8_lossy(&message));
                    },
                    LogOutput::Console { message } => {
                        console.push_str(&String::from_utf8_lossy(&message));
                    }
                }
            }
        },
        StartExecResults::Detached => {
            return Err("Exec detached unexpectedly".into());
        } 
    }

    Ok(stdout)
}

async fn upload_code(docker: &Docker, container_name: &str, code: &str) -> Result<(), Box<dyn std::error::Error>> {
    let write_config = UploadToContainerOptionsBuilder::new()
        .path("/workspace")
        .build();

    let mut archive_data = Vec::new();

    {
        let mut tar = Builder::new(&mut archive_data);
        let content = code.as_bytes();
        let mut header = tar::Header::new_gnu();
        header.set_path("main.cpp")?;
        header.set_size(content.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        tar.append(&header, &content[..])?;
        tar.finish()?;
    }

    let result = docker.upload_to_container(container_name, Some(write_config), body_full(archive_data.into())).await;

    match result {
        Ok(_) => {
            println!("✅ Code has been uploaded");
            Ok(())
        }
        Err(err) => {
            eprintln!("❌ Something went wrong: {:?}", err);
            Err(Box::new(err))
        }
    }
}

async fn delete_container(docker: &Docker, container_name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let remove_config = Some(RemoveContainerOptions {
        force: true,
        ..Default::default()
    });

    let result = docker.remove_container(container_name, remove_config).await;

    match result {
        Ok(_) => {
            println!("✅ Container has been deleted");
            Ok(())
        }
        Err(err) => {
            eprintln!("❌ Something went wrong: {:?}", err);
            Err(Box::new(err))
        }
    }
}
