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

## Second downstream inspection

User thunk: no unwind bounds reported. Only its first two instructions belong to this function.

```asm
+0x32b5f11 lea r8,[module+0x135edc00]
+0x32b5f18 jmp +0xdc7f7e3
```

Adjacent thunks repeat this 12-byte shape with different targets; the stream thunk at 0x32b612d uses the same R8 metadata and jumps to 0xdc8018e. Shared wrapper shape is not proof of shared engine receiver.

### Stream conversion

Bounds: [0xdc7c42d, 0xdc7c4b0).

```asm
+0xdc7c42d push rbp
+0xdc7c42e push r14
+0xdc7c430 push rsi
+0xdc7c431 push rdi
+0xdc7c432 push rbx
+0xdc7c433 sub rsp,0B0h
+0xdc7c43a lea rbp,[rsp+80h]
+0xdc7c442 mov qword ptr [rbp+28h],0FFFFFFFFFFFFFFFEh
+0xdc7c44a mov r14,r8
+0xdc7c44d mov [rbp+20h],rdx
+0xdc7c451 mov rbx,rcx
+0xdc7c454 push 8
+0xdc7c456 pop rcx
+0xdc7c457 push 48h
+0xdc7c459 pop rdx
+0xdc7c45a call +0x127dd0
+0xdc7c45f nop
+0xdc7c460 push 48h
+0xdc7c462 pop rcx
+0xdc7c463 mov rdi,rax
+0xdc7c466 mov rsi,[rbp+20h]
+0xdc7c46a rep movsb [rdi],[rsi]
+0xdc7c46c lea r8,[module+0x16c00190]
+0xdc7c473 lea rsi,[rbp-18h]
+0xdc7c477 mov rcx,rsi
+0xdc7c47a mov rdx,rax
+0xdc7c47d call +0x400b9b5
+0xdc7c482 lea rdi,[rbp-58h]
+0xdc7c486 mov rcx,rdi
+0xdc7c489 mov rdx,rsi
+0xdc7c48c call +0xb03cc12
+0xdc7c491 mov rcx,rbx
+0xdc7c494 mov rdx,rdi
+0xdc7c497 mov r8,r14
+0xdc7c49a call +0xb0144b3
+0xdc7c49f mov rax,rbx
+0xdc7c4a2 add rsp,0B0h
+0xdc7c4a9 pop rbx
+0xdc7c4aa pop rdi
+0xdc7c4ab pop rsi
+0xdc7c4ac pop r14
+0xdc7c4ae pop rbp
+0xdc7c4af ret
```

The first call appears to allocate storage with arguments 8 and 72 (allocator identity not independently confirmed). The 72-byte input is then copied to the returned address. The subsequent call receives output pointer, copied object pointer and static metadata at 0x16c00190. A Rust trait-object/future table is a hypothesis worth checking, not an identified type. No arithmetic on the volume field is visible in the copy itself.

### Stream next

Bounds: [0xb00ae51, 0xb00aeab).

```asm
+0xb00ae51 push rbp
+0xb00ae52 push rsi
+0xb00ae53 push rdi
+0xb00ae54 push rbx
+0xb00ae55 sub rsp,0A8h
+0xb00ae5c lea rbp,[rsp+80h]
+0xb00ae64 mov qword ptr [rbp+20h],0FFFFFFFFFFFFFFFEh
+0xb00ae6c mov rbx,rcx
+0xb00ae6f push 78h
+0xb00ae71 pop rax
+0xb00ae72 lea rdi,[rbp-60h]
+0xb00ae76 mov rcx,rax
+0xb00ae79 mov rsi,rdx
+0xb00ae7c rep movsb [rdi],[rsi]
+0xb00ae7e mov byte ptr [rbp+1Fh],1
+0xb00ae82 mov rcx,rax
+0xb00ae85 mov rdx,r8
+0xb00ae88 call +0x406b0
+0xb00ae8d nop
+0xb00ae8e mov byte ptr [rbp+1Fh],0
+0xb00ae92 lea rdx,[rbp-60h]
+0xb00ae96 mov rcx,rbx
+0xb00ae99 call +0xb00a6e5
+0xb00ae9e nop
+0xb00ae9f add rsp,0A8h
+0xb00aea6 pop rbx
+0xb00aea7 pop rdi
+0xb00aea8 pop rsi
+0xb00aea9 pop rbp
+0xb00aeaa ret
```

This wrapper copies 120 bytes, then calls two helpers. The layout of this second object is unknown; do not assume the previous +0x18 volume offset still applies to it.

## Next inspection

- Read 32 bytes at static candidate metadata 0x16c00190; test whether the words are consistent with a Rust trait vtable (drop, size, alignment, method pointer). If so, inspect the candidate method before deciding it is Future::poll.
- Disassemble user thunk target 0xdc7f7e3 and stream helper 0x400b9b5. Inspect 0xb00a6e5 only if needed after classifying the task construction.
- Prefer following the actual operation body rather than generic scheduling wrappers. Do not equate packaging with engine receipt.
- No additional dynamic trace or runtime change has been performed. The clamp and effective gain remain unverified.
