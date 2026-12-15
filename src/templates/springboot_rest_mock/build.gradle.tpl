plugins {
    id 'java'
    id 'org.springframework.boot' version '@@SPRING_BOOT_VERSION@@'
    id 'io.spring.dependency-management' version '1.1.7'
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
    implementation 'org.springframework.boot:spring-boot-starter-webmvc'
    implementation 'org.springframework.boot:spring-boot-starter-actuator'
}
