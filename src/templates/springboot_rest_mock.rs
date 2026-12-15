use crate::templates::springboot_common::{
    BuildTool, DEFAULT_GROUP_ID, SPRING_BOOT_VERSION, build_command, is_valid_java_package,
    is_valid_java_type_name, is_valid_project_name, package_path, pluralize_resource,
    prompt_build_tool, prompt_validated, render_template, run_command, verify_requirements,
    write_project,
};
use dialoguer::{Confirm, Input, theme::ColorfulTheme};
use std::error::Error;
use std::path::PathBuf;

const APPLICATION_TEMPLATE: &str = include_str!("springboot_rest_mock/Application.java.tpl");
const MODEL_TEMPLATE: &str = include_str!("springboot_rest_mock/Resource.java.tpl");
const STORE_TEMPLATE: &str = include_str!("springboot_rest_mock/MockStore.java.tpl");
const CONTROLLER_TEMPLATE: &str = include_str!("springboot_rest_mock/MockController.java.tpl");
const POM_TEMPLATE: &str = include_str!("springboot_rest_mock/pom.xml.tpl");
const GRADLE_TEMPLATE: &str = include_str!("springboot_rest_mock/build.gradle.tpl");

pub fn run() {
    if let Err(error) = run_interactive() {
        eprintln!("Spring Boot REST setup failed: {error}");
    }
}

fn run_interactive() -> Result<(), Box<dyn Error>> {
    println!("--- Spring Boot REST Mock Project Generator ---");

    let project_name = prompt_validated(
        "Project Name",
        "springboot-rest-mock-service",
        is_valid_project_name,
        "Use letters, numbers, dots, underscores, or hyphens; start with a letter or number.",
    )?;
    let group_id = prompt_validated(
        "Group ID / Base Package",
        DEFAULT_GROUP_ID,
        is_valid_java_package,
        "Enter a valid Java package, for example id.or.votagers.mock.",
    )?;
    let resource_name = prompt_validated(
        "Resource Name (e.g., User)",
        "User",
        is_valid_resource_name,
        "Enter a valid Java type name other than Application.",
    )?;
    let build_tool = prompt_build_tool()?;
    let target_directory = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Target Directory")
        .default("../".to_string())
        .interact_text()?;

    println!("\nTemplate: Spring Boot REST Mock Project");
    println!("Project: {project_name}");
    println!("Group ID / package: {group_id}");
    println!("Resource: {resource_name}");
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

    verify_requirements(build_tool, false)?;
    let files = project_files(&project_name, &group_id, &resource_name, build_tool);
    let path = write_project(&PathBuf::from(target_directory), &project_name, files)?;
    println!("\nProject created successfully at: {}", path.display());
    println!("Run it with: cd {:?} && {}", path, run_command(build_tool));
    println!(
        "REST API base path: /api/{}",
        pluralize_resource(&resource_name)
    );
    println!("Health endpoint: http://localhost:8080/actuator/health");
    Ok(())
}

fn is_valid_resource_name(value: &str) -> bool {
    is_valid_java_type_name(value) && value != "Application"
}

fn project_files(
    project_name: &str,
    group_id: &str,
    resource_name: &str,
    build_tool: BuildTool,
) -> Vec<(PathBuf, String)> {
    let package_directory = package_path(group_id);
    let collection_path = pluralize_resource(resource_name);
    let replacements = [
        ("@@PACKAGE@@", group_id),
        ("@@RESOURCE@@", resource_name),
        ("@@COLLECTION@@", collection_path.as_str()),
    ];
    let mut files = vec![
        (
            PathBuf::from("src/main/java")
                .join(&package_directory)
                .join("Application.java"),
            render_template(APPLICATION_TEMPLATE, &replacements),
        ),
        (
            PathBuf::from("src/main/java")
                .join(&package_directory)
                .join(format!("{resource_name}.java")),
            render_template(MODEL_TEMPLATE, &replacements),
        ),
        (
            PathBuf::from("src/main/java")
                .join(&package_directory)
                .join(format!("{resource_name}MockStore.java")),
            render_template(STORE_TEMPLATE, &replacements),
        ),
        (
            PathBuf::from("src/main/java")
                .join(&package_directory)
                .join(format!("{resource_name}Controller.java")),
            render_template(CONTROLLER_TEMPLATE, &replacements),
        ),
        (
            PathBuf::from("src/main/resources/application.yml"),
            include_str!("springboot_rest_mock/application.yml.tpl").to_string(),
        ),
        (
            PathBuf::from("README.md"),
            render_template(
                include_str!("springboot_rest_mock/README.md.tpl"),
                &[
                    ("@@PROJECT@@", project_name),
                    ("@@RESOURCE@@", resource_name),
                    ("@@COLLECTION@@", collection_path.as_str()),
                    ("@@GROUP_ID@@", group_id),
                    ("@@BUILD_TOOL@@", build_tool.label()),
                    ("@@BUILD_REQUIREMENT@@", build_tool.requirement(false)),
                    ("@@RUN_COMMAND@@", run_command(build_tool)),
                    ("@@BUILD_COMMAND@@", build_command(build_tool)),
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
                    include_str!("springboot_rest_mock/settings.gradle.tpl"),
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
    fn rest_template_generates_crud_routes_and_selected_build_files() {
        let files = project_files(
            "springboot-rest-mock",
            "id.or.votagers.mock",
            "Category",
            BuildTool::Maven,
        );
        let controller = files
            .iter()
            .find(|(path, _)| path.ends_with("CategoryController.java"))
            .map(|(_, contents)| contents)
            .expect("controller should be generated");
        let readme = files
            .iter()
            .find(|(path, _)| path == Path::new("README.md"))
            .map(|(_, contents)| contents)
            .expect("README should be generated");

        assert!(controller.contains("@RequestMapping(\"/api/categories\")"));
        assert!(controller.contains("@PostMapping"));
        assert!(controller.contains("@GetMapping"));
        assert!(controller.contains("@PutMapping(\"/{id}\")"));
        assert!(controller.contains("@DeleteMapping(\"/{id}\")"));
        assert!(readme.contains("## Build"));
        assert!(readme.contains("mvn test"));
        assert!(readme.contains("## Run"));
        assert!(files.iter().all(|(_, contents)| !contents.contains("@@")));
        assert!(files.iter().any(|(path, _)| path == Path::new("pom.xml")));
        assert!(
            !files
                .iter()
                .any(|(path, _)| path == Path::new("build.gradle"))
        );
    }

    #[test]
    fn rest_gradle_project_contains_gradle_configuration() {
        let files = project_files(
            "springboot-rest-mock",
            "id.or.votagers.mock",
            "User",
            BuildTool::Gradle,
        );

        assert!(
            files
                .iter()
                .any(|(path, _)| path == Path::new("build.gradle"))
        );
        assert!(
            files
                .iter()
                .any(|(path, _)| path == Path::new("settings.gradle"))
        );
        assert!(!files.iter().any(|(path, _)| path == Path::new("pom.xml")));
    }
}
