use crate::templates::springboot_common::{
    BuildTool, DEFAULT_GROUP_ID, SPRING_BOOT_VERSION, build_command, is_valid_java_package,
    is_valid_java_type_name, is_valid_project_name, package_path, prompt_build_tool,
    prompt_validated, render_template, run_command, verify_requirements, write_project,
};
use dialoguer::{Confirm, Input, theme::ColorfulTheme};
use std::error::Error;
use std::path::PathBuf;

const APPLICATION_TEMPLATE: &str = include_str!("springboot_grpc_mock/Application.java.tpl");
const SERVICE_TEMPLATE: &str = include_str!("springboot_grpc_mock/MockGrpcService.java.tpl");
const PROTO_TEMPLATE: &str = include_str!("springboot_grpc_mock/service.proto.tpl");
const POM_TEMPLATE: &str = include_str!("springboot_grpc_mock/pom.xml.tpl");
const GRADLE_TEMPLATE: &str = include_str!("springboot_grpc_mock/build.gradle.tpl");

pub fn run() {
    if let Err(error) = run_interactive() {
        eprintln!("Spring Boot gRPC setup failed: {error}");
    }
}

fn run_interactive() -> Result<(), Box<dyn Error>> {
    println!("--- Spring Boot gRPC Mock Project Generator (Unary CRUD) ---");

    let project_name = prompt_validated(
        "Project Name",
        "springboot-grpc-mock-service",
        is_valid_project_name,
        "Use letters, numbers, dots, underscores, or hyphens; start with a letter or number.",
    )?;
    let group_id = prompt_validated(
        "Group ID / Base Package",
        DEFAULT_GROUP_ID,
        is_valid_java_package,
        "Enter a valid Java package, for example id.or.votagers.mock.",
    )?;
    let service_name = prompt_validated(
        "Service Name (e.g., User)",
        "User",
        is_valid_java_type_name,
        "Enter a valid Java type name starting with an uppercase letter.",
    )?;
    let build_tool = prompt_build_tool()?;
    let target_directory = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Target Directory")
        .default("../".to_string())
        .interact_text()?;

    println!("\nTemplate: Spring Boot gRPC Mock Project");
    println!("Project: {project_name}");
    println!("Group ID / package: {group_id}");
    println!("Service: {service_name}");
    println!("Build tool: {}", build_tool.label());
    println!(
        "Target: {}",
        PathBuf::from(&target_directory)
            .join(&project_name)
            .display()
    );
    if !Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Generate this project?")
        .default(true)
        .interact()?
    {
        println!("Generation cancelled.");
        return Ok(());
    }

    verify_requirements(build_tool, true)?;
    let files = project_files(&project_name, &group_id, &service_name, build_tool);
    let path = write_project(&PathBuf::from(target_directory), &project_name, files)?;
    println!("\nProject created successfully at: {}", path.display());
    println!("Run it with: cd {:?} && {}", path, run_command(build_tool));
    println!("gRPC server listens on localhost:9090.");
    Ok(())
}

fn project_files(
    project_name: &str,
    group_id: &str,
    service_name: &str,
    build_tool: BuildTool,
) -> Vec<(PathBuf, String)> {
    let proto_package = format!("{group_id}.proto");
    let package_directory = package_path(&proto_package);
    let service_lower = service_name.to_ascii_lowercase();
    let replacements = [
        ("@@PACKAGE@@", group_id),
        ("@@PROTO_PACKAGE@@", proto_package.as_str()),
        ("@@SERVICE@@", service_name),
        ("@@SERVICE_LOWER@@", service_lower.as_str()),
    ];
    let proto_path = match build_tool {
        BuildTool::Maven => "src/main/protobuf",
        BuildTool::Gradle => "src/main/proto",
    };
    let mut files = vec![
        (
            PathBuf::from("src/main/java")
                .join(package_path(group_id))
                .join("Application.java"),
            render_template(APPLICATION_TEMPLATE, &replacements),
        ),
        (
            PathBuf::from("src/main/java")
                .join(&package_directory)
                .join(format!("{service_name}GrpcService.java")),
            render_template(SERVICE_TEMPLATE, &replacements),
        ),
        (
            PathBuf::from(proto_path).join(format!("{service_lower}.proto")),
            render_template(PROTO_TEMPLATE, &replacements),
        ),
        (
            PathBuf::from("src/main/resources/application.yml"),
            include_str!("springboot_grpc_mock/application.yml.tpl").to_string(),
        ),
        (
            PathBuf::from("README.md"),
            render_template(
                include_str!("springboot_grpc_mock/README.md.tpl"),
                &[
                    ("@@PROJECT@@", project_name),
                    ("@@SERVICE@@", service_name),
                    ("@@SERVICE_LOWER@@", service_lower.as_str()),
                    ("@@GROUP_ID@@", group_id),
                    ("@@BUILD_TOOL@@", build_tool.label()),
                    ("@@BUILD_REQUIREMENT@@", build_tool.requirement(true)),
                    ("@@RUN_COMMAND@@", run_command(build_tool)),
                    ("@@BUILD_COMMAND@@", build_command(build_tool)),
                    ("@@PROTO_PATH@@", proto_path),
                ],
            ),
        ),
    ];

    match build_tool {
        BuildTool::Maven => files.push((
            PathBuf::from("pom.xml"),
            render_template(
                POM_TEMPLATE,
                &[
                    ("@@PROJECT@@", project_name),
                    ("@@GROUP_ID@@", group_id),
                    ("@@SPRING_BOOT_VERSION@@", SPRING_BOOT_VERSION),
                ],
            ),
        )),
        BuildTool::Gradle => {
            files.push((
                PathBuf::from("settings.gradle"),
                render_template(
                    include_str!("springboot_grpc_mock/settings.gradle.tpl"),
                    &[("@@PROJECT@@", project_name)],
                ),
            ));
            files.push((
                PathBuf::from("build.gradle"),
                render_template(
                    GRADLE_TEMPLATE,
                    &[
                        ("@@GROUP_ID@@", group_id),
                        ("@@SPRING_BOOT_VERSION@@", SPRING_BOOT_VERSION),
                    ],
                ),
            ));
        }
    }

    files
}

#[cfg(test)]
mod tests {
    use super::{BuildTool, project_files};
    use std::path::Path;

    #[test]
    fn grpc_template_generates_crud_service_and_build_configuration() {
        let files = project_files(
            "springboot-grpc-mock",
            "id.or.votagers.mock",
            "User",
            BuildTool::Maven,
        );
        let proto = files
            .iter()
            .find(|(path, _)| path.ends_with("user.proto"))
            .map(|(_, contents)| contents)
            .expect("proto definition should be generated");
        let service = files
            .iter()
            .find(|(path, _)| path.ends_with("UserGrpcService.java"))
            .map(|(_, contents)| contents)
            .expect("gRPC service should be generated");
        let readme = files
            .iter()
            .find(|(path, _)| path == Path::new("README.md"))
            .map(|(_, contents)| contents)
            .expect("README should be generated");

        assert!(proto.contains("rpc Create"));
        assert!(proto.contains("rpc Get"));
        assert!(proto.contains("rpc Update"));
        assert!(proto.contains("rpc Delete"));
        assert!(proto.contains("rpc List"));
        assert!(service.contains("ConcurrentHashMap"));
        assert!(service.contains("UserServiceGrpc.UserServiceImplBase"));
        assert!(readme.contains("src/main/protobuf/user.proto"));
        assert!(readme.contains("user.UserService.Create"));
        assert!(files.iter().all(|(_, contents)| !contents.contains("@@")));
        assert!(files.iter().any(|(path, _)| path == Path::new("pom.xml")));
        assert!(
            !files
                .iter()
                .any(|(path, _)| path == Path::new("build.gradle"))
        );
    }

    #[test]
    fn grpc_gradle_project_places_proto_in_gradle_source_directory() {
        let files = project_files(
            "springboot-grpc-mock",
            "id.or.votagers.mock",
            "User",
            BuildTool::Gradle,
        );

        assert!(
            files
                .iter()
                .any(|(path, _)| path == Path::new("src/main/proto/user.proto"))
        );
        assert!(
            files
                .iter()
                .any(|(path, _)| path == Path::new("build.gradle"))
        );
        assert!(!files.iter().any(|(path, _)| path == Path::new("pom.xml")));
    }
}
