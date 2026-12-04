# Downstream transport investigation

2026-12-04, Phoenix 0.1.0.2383; [fingerprint](BUILD_FINGERPRINT.md). Original disassembly supplied by the developer from live DevTools. Absolute call operands normalized to RVAs using the previously observed module base 0x7ff6fa450000. This is static analysis, not a new dynamic measurement.

## User downstream

Bounds: [0x32ae03b, 0x32ae0b2).

```asm
+0x32ae03b push rbp
+0x32ae03c push rsi
+0x32ae03d push rdi
+0x32ae03e sub rsp,90h
+0x32ae045 lea rbp,[rsp+80h]
+0x32ae04d mov qword ptr [rbp+8],0FFFFFFFFFFFFFFFEh
+0x32ae055 mov [rbp-8],rdx
+0x32ae059 mov rdi,rcx
+0x32ae05c mov byte ptr [rbp+7],1
+0x32ae060 lea rcx,[module+0x135edbe0]
+0x32ae067 call +0x5f54530
+0x32ae06c nop
+0x32ae06d mov rsi,rdx
+0x32ae070 mov [rbp-10h],rdx
+0x32ae074 lea rdx,[rbp-58h]
+0x32ae078 mov [rdx],rax
+0x32ae07b mov rax,[rbp-8]
+0x32ae07f movups xmm0,[rax]
+0x32ae082 movups [rdx+8],xmm0
+0x32ae086 mov rax,[rax+10h]
+0x32ae08a mov [rdx+18h],rax
+0x32ae08e mov byte ptr [rdx+41h],0
+0x32ae092 mov rcx,rdi
+0x32ae095 call +0x32b5f11
+0x32ae09a nop
+0x32ae09b mov rcx,rax
+0x32ae09e call +0x5fdd29
+0x32ae0a3 nop
+0x32ae0a4 mov rax,rsi
+0x32ae0a7 add rsp,90h
+0x32ae0ae pop rdi
+0x32ae0af pop rsi
+0x32ae0b0 pop rbp
+0x32ae0b1 ret
```

The same copy shape as stream helper 0x32b16aa: 16 input bytes copied to destination+8, final 8 bytes to +0x18. The f32 previously measured at input+0x10 moves to +0x18 without arithmetic in this helper. The larger structure begins with a value from the first call; a flag at +0x41 is zeroed. Its type and first call's semantics remain unknown. User next call 0x32b5f11 receives context and a pointer to the larger structure; its behavior is not yet known.

## Stream dispatch

Bounds: [0xdc8018e, 0xdc801c5).

```asm
+0xdc8018e push rsi
+0xdc8018f push rdi
+0xdc80190 push rbx
+0xdc80191 sub rsp,0A0h
+0xdc80198 mov rsi,r8
+0xdc8019b mov rdi,rcx
+0xdc8019e lea rbx,[rsp+28h]
+0xdc801a3 mov rcx,rbx
+0xdc801a6 call +0xdc7c42d
+0xdc801ab mov rcx,rdi
+0xdc801ae mov rdx,rbx
+0xdc801b1 mov r8,rsi
+0xdc801b4 call +0xb00ae51
+0xdc801b9 nop
+0xdc801ba add rsp,0A0h
+0xdc801c1 pop rbx
+0xdc801c2 pop rdi
+0xdc801c3 pop rsi
+0xdc801c4 ret
```

The first call receives the local buffer pointer in RCX while incoming RDX is unchanged at that call. The second receives original context, local buffer and saved R8 metadata. This suggests an adapter or conversion followed by a downstream call, not necessarily actual engine transport. No visible clamp arithmetic in the wrapper itself; its callees are unresolved.

## Next inspection

1. User 0x32b5f11: determine whether it is a thunk, and whether it converges with stream dispatch.
2. Stream 0xdc7c42d: inspect whether it copies/transforms the input structure; locate any actual handling of the volume field.
3. Stream 0xb00ae51: inspect next call and context shape. If large, narrow by relevant call edges rather than reading unrelated code.
4. Only then choose a dynamic numeric trace at a later boundary. Do not treat this static copy as proof of engine receipt.

The fact that user and stream helpers share the 24-byte copy shape is a useful lead, not proof they use the same command type or receiver. No new audio test or runtime patch was performed in this step.
