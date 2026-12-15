package @@PACKAGE@@;

import java.net.URI;

import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.DeleteMapping;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.PutMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;
import org.springframework.web.server.ResponseStatusException;

@RestController
@RequestMapping("/api/@@COLLECTION@@")
public class @@RESOURCE@@Controller {
    private final @@RESOURCE@@MockStore store;

    public @@RESOURCE@@Controller(@@RESOURCE@@MockStore store) {
        this.store = store;
    }

    @PostMapping
    public ResponseEntity<@@RESOURCE@@> create(@RequestBody ResourceRequest request) {
        String name = requiredName(request);
        @@RESOURCE@@ created = store.create(name);
        return ResponseEntity.created(URI.create("/api/@@COLLECTION@@/" + created.id())).body(created);
    }

    @GetMapping
    public java.util.List<@@RESOURCE@@> list() {
        return store.findAll();
    }

    @GetMapping("/{id}")
    public @@RESOURCE@@ get(@PathVariable long id) {
        @@RESOURCE@@ resource = store.findById(id);
        if (resource == null) {
            throw new ResponseStatusException(HttpStatus.NOT_FOUND, "@@RESOURCE@@ not found");
        }
        return resource;
    }

    @PutMapping("/{id}")
    public @@RESOURCE@@ update(@PathVariable long id, @RequestBody ResourceRequest request) {
        @@RESOURCE@@ updated = store.update(id, requiredName(request));
        if (updated == null) {
            throw new ResponseStatusException(HttpStatus.NOT_FOUND, "@@RESOURCE@@ not found");
        }
        return updated;
    }

    @DeleteMapping("/{id}")
    public ResponseEntity<Void> delete(@PathVariable long id) {
        if (!store.delete(id)) {
            throw new ResponseStatusException(HttpStatus.NOT_FOUND, "@@RESOURCE@@ not found");
        }
        return ResponseEntity.noContent().build();
    }

    private String requiredName(ResourceRequest request) {
        if (request == null || request.name() == null || request.name().isBlank()) {
            throw new ResponseStatusException(HttpStatus.BAD_REQUEST, "name is required");
        }
        return request.name().trim();
    }

    public record ResourceRequest(String name) {
    }
}
