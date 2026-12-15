plugins {
    id 'java'
    id 'org.springframework.boot' version '@@SPRING_BOOT_VERSION@@'
    id 'io.spring.dependency-management' version '1.1.7'
    id 'com.google.protobuf' version '0.10.1'
}

group = '@@GROUP_ID@@'
version = '0.1.0-SNAPSHOT'

java {
    toolchain {
        languageVersion = JavaLanguageVersion.of(17)
    }
}

repositories {
    mavenCentral()
}

dependencies {
    implementation 'org.springframework.boot:spring-boot-starter-grpc-server'
}

protobuf {
    protoc {
        artifact = 'com.google.protobuf:protoc:4.33.0'
    }
    plugins {
        grpc {
            artifact = 'io.grpc:protoc-gen-grpc-java:1.84.1'
        }
    }
    generateProtoTasks {
        all().each { task ->
            task.plugins {
                grpc {}
            }
        }
    }
}
