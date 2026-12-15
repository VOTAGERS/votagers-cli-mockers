package @@PACKAGE@@;

import java.util.Comparator;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicLong;

import org.springframework.stereotype.Component;

@Component
public class @@RESOURCE@@MockStore {
    private final ConcurrentHashMap<Long, @@RESOURCE@@> records = new ConcurrentHashMap<>();
    private final AtomicLong sequence = new AtomicLong();

    public @@RESOURCE@@ create(String name) {
        long id = sequence.incrementAndGet();
        @@RESOURCE@@ resource = new @@RESOURCE@@(id, name);
        records.put(id, resource);
        return resource;
    }

    public List<@@RESOURCE@@> findAll() {
        return records.values().stream()
                .sorted(Comparator.comparingLong(@@RESOURCE@@::id))
                .toList();
    }

    public @@RESOURCE@@ findById(long id) {
        return records.get(id);
    }

    public @@RESOURCE@@ update(long id, String name) {
        return records.computeIfPresent(id, (key, current) -> new @@RESOURCE@@(id, name));
    }

    public boolean delete(long id) {
        return records.remove(id) != null;
    }
}
