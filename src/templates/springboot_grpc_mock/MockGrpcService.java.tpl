package @@PROTO_PACKAGE@@;

import java.util.Comparator;
import java.util.List;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicLong;

import io.grpc.Status;
import io.grpc.stub.StreamObserver;
import org.springframework.stereotype.Service;

@Service
public class @@SERVICE@@GrpcService extends @@SERVICE@@ServiceGrpc.@@SERVICE@@ServiceImplBase {
    private final ConcurrentHashMap<String, @@SERVICE@@> records = new ConcurrentHashMap<>();
    private final AtomicLong sequence = new AtomicLong();

    @Override
    public void create(Create@@SERVICE@@Request request, StreamObserver<Create@@SERVICE@@Response> observer) {
        String id = Long.toString(sequence.incrementAndGet());
        @@SERVICE@@ record = @@SERVICE@@.newBuilder()
                .setId(id)
                .setName(request.getName())
                .build();
        records.put(id, record);
        observer.onNext(Create@@SERVICE@@Response.newBuilder().setData(record).build());
        observer.onCompleted();
    }

    @Override
    public void get(Get@@SERVICE@@Request request, StreamObserver<Get@@SERVICE@@Response> observer) {
        @@SERVICE@@ record = records.get(request.getId());
        if (record == null) {
            observer.onError(Status.NOT_FOUND.withDescription("@@SERVICE@@ not found").asRuntimeException());
            return;
        }
        observer.onNext(Get@@SERVICE@@Response.newBuilder().setData(record).build());
        observer.onCompleted();
    }

    @Override
    public void update(Update@@SERVICE@@Request request, StreamObserver<Update@@SERVICE@@Response> observer) {
        @@SERVICE@@ updated = records.computeIfPresent(
                request.getId(),
                (id, current) -> current.toBuilder().setName(request.getName()).build());
        if (updated == null) {
            observer.onError(Status.NOT_FOUND.withDescription("@@SERVICE@@ not found").asRuntimeException());
            return;
        }
        observer.onNext(Update@@SERVICE@@Response.newBuilder().setData(updated).build());
        observer.onCompleted();
    }

    @Override
    public void delete(Delete@@SERVICE@@Request request, StreamObserver<Delete@@SERVICE@@Response> observer) {
        boolean deleted = records.remove(request.getId()) != null;
        observer.onNext(Delete@@SERVICE@@Response.newBuilder().setSuccess(deleted).build());
        observer.onCompleted();
    }

    @Override
    public void list(List@@SERVICE@@Request request, StreamObserver<List@@SERVICE@@Response> observer) {
        List<@@SERVICE@@> items = records.values().stream()
                .sorted(Comparator.comparingLong(record -> Long.parseLong(record.getId())))
                .toList();
        observer.onNext(List@@SERVICE@@Response.newBuilder().addAllItems(items).build());
        observer.onCompleted();
    }
}
