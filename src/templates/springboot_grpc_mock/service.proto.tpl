syntax = "proto3";

package @@SERVICE_LOWER@@;

option java_multiple_files = true;
option java_package = "@@PROTO_PACKAGE@@";
option java_outer_classname = "@@SERVICE@@Proto";

service @@SERVICE@@Service {
  rpc Create (Create@@SERVICE@@Request) returns (Create@@SERVICE@@Response);
  rpc Get (Get@@SERVICE@@Request) returns (Get@@SERVICE@@Response);
  rpc Update (Update@@SERVICE@@Request) returns (Update@@SERVICE@@Response);
  rpc Delete (Delete@@SERVICE@@Request) returns (Delete@@SERVICE@@Response);
  rpc List (List@@SERVICE@@Request) returns (List@@SERVICE@@Response);
}

message @@SERVICE@@ {
  string id = 1;
  string name = 2;
}

message Create@@SERVICE@@Request {
  string name = 1;
}
message Create@@SERVICE@@Response {
  @@SERVICE@@ data = 1;
}

message Get@@SERVICE@@Request {
  string id = 1;
}
message Get@@SERVICE@@Response {
  @@SERVICE@@ data = 1;
}

message Update@@SERVICE@@Request {
  string id = 1;
  string name = 2;
}
message Update@@SERVICE@@Response {
  @@SERVICE@@ data = 1;
}

message Delete@@SERVICE@@Request {
  string id = 1;
}
message Delete@@SERVICE@@Response {
  bool success = 1;
}

message List@@SERVICE@@Request {}
message List@@SERVICE@@Response {
  repeated @@SERVICE@@ items = 1;
}
