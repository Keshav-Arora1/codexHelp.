# Protocol Notes

`shared/protocol/packets.proto` defines the compact protobuf schema used by Rust daemon.

Generation commands:

```bash
protoc --proto_path=shared/protocol --cpp_out=shared/protocol/gen/cpp shared/protocol/packets.proto
protoc --proto_path=shared/protocol --rust_out=shared/protocol/gen/rust shared/protocol/packets.proto
```

Sprint-0 Android JNI path currently uses an equivalent compact packed struct for fast bring-up; Sprint-1 migrates hot path to protobuf binary serialization in C++.
