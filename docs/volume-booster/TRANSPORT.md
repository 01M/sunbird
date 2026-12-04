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

## Third downstream inspection

### User dispatch

Bounds: [0xdc7f7e3, 0xdc7f81a).

```asm
+0xdc7f7e3 push rsi
+0xdc7f7e4 push rdi
+0xdc7f7e5 push rbx
+0xdc7f7e6 sub rsp,0A0h
+0xdc7f7ed mov rsi,r8
+0xdc7f7f0 mov rdi,rcx
+0xdc7f7f3 lea rbx,[rsp+28h]
+0xdc7f7f8 mov rcx,rbx
+0xdc7f7fb call +0xdc7a4a9
+0xdc7f800 mov rcx,rdi
+0xdc7f803 mov rdx,rbx
+0xdc7f806 mov r8,rsi
+0xdc7f809 call +0xb00ae51
+0xdc7f80e nop
+0xdc7f80f add rsp,0A0h
+0xdc7f816 pop rbx
+0xdc7f817 pop rdi
+0xdc7f818 pop rsi
+0xdc7f819 ret
```

This wrapper matches the stream dispatch shape. It calls a different conversion (0xdc7a4a9 instead of 0xdc7c42d) and the same common helper 0xb00ae51. Shared helper confirmed statically; engine transport not yet established.

### Stream object construction

Bounds: [0x400b9b5, 0x400ba0c).

```asm
+0x400b9b5 push rbp
+0x400b9b6 push rsi
+0x400b9b7 push rdi
+0x400b9b8 push rbx
+0x400b9b9 sub rsp,68h
+0x400b9bd lea rbp,[rsp+60h]
+0x400b9c2 mov qword ptr [rbp],0FFFFFFFFFFFFFFFEh
+0x400b9ca mov rdi,r8
+0x400b9cd mov rbx,rdx
+0x400b9d0 mov rsi,rcx
+0x400b9d3 mov [rbp-18h],rdx
+0x400b9d7 mov [rbp-10h],r8
+0x400b9db mov byte ptr [rbp-1],1
+0x400b9df lea rcx,[rbp-40h]
+0x400b9e3 call +0xb495959
+0x400b9e8 nop
+0x400b9e9 mov byte ptr [rbp-1],0
+0x400b9ed lea r9,[rbp-40h]
+0x400b9f1 mov rcx,rsi
+0x400b9f4 mov rdx,rbx
+0x400b9f7 mov r8,rdi
+0x400b9fa call +0xb03cbee
+0x400b9ff nop
+0x400ba00 mov rax,rsi
+0x400ba03 add rsp,68h
+0x400ba07 pop rbx
+0x400ba08 pop rdi
+0x400ba09 pop rsi
+0x400ba0a pop rbp
+0x400ba0b ret
```

Preserves the original object and metadata pointers across a helper call, then passes both and a local buffer pointer to 0xb03cbee. No direct gain arithmetic identified.

### Candidate trait vtable

Original 32 bytes from 0x16c00190:

```text
80 c3 0b 08 f7 7f 00 00 48 00 00 00 00 00 00 00 08 00 00 00 00 00 00 00 50 9f 11 08 f7 7f 00 00
```

Decoded as four little-endian 64-bit words:

| Offset | Value | Interpretation |
| --- | --- | --- |
| 0x00 | 0x7ff7080bc380 (RVA 0xdc6c380) | Candidate drop |
| 0x08 | 72 | Object size |
| 0x10 | 8 | Alignment |
| 0x18 | 0x7ff708119f50 (RVA 0xdcc9f50) | Candidate trait method |

Strong structural evidence of a Rust trait-object vtable; size and alignment match the earlier allocation arguments. The method is a candidate operation body, not yet identified as Future::poll. The actual operation has not been traced dynamically at this boundary.

## Fourth downstream inspection

### Stream operation method

Bounds: [0xdcc9f50, 0xdcca0e3). State dispatch through byte +0x41 and a jump table at 0x16c0997c is consistent with a Rust async state machine. Selected original instructions, normalized to RVAs:

```asm
+0xdcc9f6c movzx eax,byte ptr [rcx+41h]
+0xdcc9f70 lea rdx,[module+0x16c0997c]
+0xdcc9f77 movsxd rax,[rdx+rax*4]
+0xdcc9f7b add rax,rdx
+0xdcc9f7e jmp rax
+0xdcc9f80 mov byte ptr [rcx+40h],1
+0xdcc9f84 mov rax,[rcx]
+0xdcc9f87 mov [rcx+20h],rax
+0xdcc9f8b movups xmm0,[rcx+8]
+0xdcc9f8f movups [rcx+28h],xmm0
+0xdcc9f93 mov rax,[rcx+18h]
+0xdcc9f97 mov [rcx+38h],rax
+0xdcc9f9b lea rax,[rcx+28h]
+0xdcc9f9f mov [rbp+0B0h],rax
+0xdcc9fa6 movzx eax,byte ptr [rcx+3Ch]
+0xdcc9faa test eax,eax
+0xdcc9fac mov [rbp+0B8h],rcx
+0xdcc9fb3 jne +0xdcca0a4
+0xdcc9fb9 cmp byte ptr [rcx+3Dh],0
+0xdcc9fbd je +0xdcca00e
+0xdcc9fbf mov rax,[rbp+0B8h]
+0xdcc9fc6 movss xmm0,[rax+38h]
+0xdcc9fcb xorps xmm1,xmm1
+0xdcc9fce ucomiss xmm0,xmm1
+0xdcc9fd1 jbe +0xdcca00e
+0xdcc9fd3 mov rax,[rbp+0B8h]
+0xdcc9fda lea rsi,[rax+30h]
+0xdcc9fde mov rdx,[rax+28h]
+0xdcc9fe2 mov r8b,[rax+3Eh]
+0xdcc9fe6 mov rcx,rsi
+0xdcc9fe9 call +0x31ca708
+0xdcc9fee nop
+0xdcc9fef test al,al
+0xdcc9ff1 je +0xdcca00e
+0xdcc9ff3 mov rax,[rbp+0B8h]
+0xdcc9ffa mov rdx,[rax+28h]
+0xdcc9ffe mov r8b,[rax+3Eh]
+0xdcca002 mov rcx,rsi
+0xdcca005 xor r9d,r9d
+0xdcca008 call +0x31cac5e
+0xdcca00d nop
+0xdcca00e mov rax,[rbp+0B8h]
+0xdcca015 lea rsi,[rax+30h]
+0xdcca019 mov rdx,[rax+28h]
+0xdcca01d mov r8b,[rax+3Eh]
+0xdcca021 movss xmm3,[rax+38h]
+0xdcca026 mov al,[rax+3Fh]
+0xdcca029 mov [rsp+20h],al
+0xdcca02d mov rcx,rsi
+0xdcca030 call +0x31cadc4
+0xdcca035 nop
+0xdcca036 mov rcx,rsi
+0xdcca039 call +0x3c490
+0xdcca03e nop
+0xdcca03f mov rax,[rbp+0B8h]
+0xdcca046 mov byte ptr [rax+3Ch],1
+0xdcca04a or dword ptr [rbp-50h],0FFFFFFFFh
+0xdcca04e mov rcx,[rbp+0B0h]
+0xdcca055 call +0x6d80630
+0xdcca05a nop
+0xdcca05b mov rax,[rbp+0B8h]
+0xdcca062 mov byte ptr [rax+40h],0
+0xdcca066 mov rdx,[rax+20h]
+0xdcca06a lea rcx,[rbp+30h]
+0xdcca06e lea r8,[rbp-50h]
+0xdcca072 call +0x5f848b0
+0xdcca077 nop
+0xdcca078 mov rax,[rbp+0B8h]
+0xdcca07f mov byte ptr [rax+40h],0
+0xdcca083 lea rcx,[rbp+30h]
+0xdcca087 call +0xdc690ce
+0xdcca08c nop
+0xdcca08d mov rax,[rbp+0B8h]
+0xdcca094 mov byte ptr [rax+41h],1
+0xdcca098 xor eax,eax
+0xdcca09a add rsp,148h
+0xdcca0a1 pop rsi
+0xdcca0a2 pop rbp
+0xdcca0a3 ret
```

The remaining instructions in the supplied function are exceptional-state branches ending in UD2. The normal state copies the captured f32 from +0x18 to +0x38 and later loads it into XMM3 for 0x31cadc4, along with context/identifier-like arguments in RCX/RDX, a byte in R8 and another byte on the stack. The exact meanings of these non-float arguments are not established. A comparison with zero gates a preceding conditional path; no upper bound arithmetic is visible in this method. The callee is not yet identified as the engine setter. The float flow is statically traced, not dynamically measured at this new boundary.

### User conversion

Bounds: [0xdc7a4a9, 0xdc7a52c). Same allocation and copying pattern as stream conversion.

```asm
+0xdc7a4a9 push rbp
+0xdc7a4aa push r14
+0xdc7a4ac push rsi
+0xdc7a4ad push rdi
+0xdc7a4ae push rbx
+0xdc7a4af sub rsp,0B0h
+0xdc7a4b6 lea rbp,[rsp+80h]
+0xdc7a4be mov qword ptr [rbp+28h],0FFFFFFFFFFFFFFFEh
+0xdc7a4c6 mov r14,r8
+0xdc7a4c9 mov [rbp+20h],rdx
+0xdc7a4cd mov rbx,rcx
+0xdc7a4d0 push 8
+0xdc7a4d2 pop rcx
+0xdc7a4d3 push 48h
+0xdc7a4d5 pop rdx
+0xdc7a4d6 call +0x127dd0
+0xdc7a4db nop
+0xdc7a4dc push 48h
+0xdc7a4de pop rcx
+0xdc7a4df mov rdi,rax
+0xdc7a4e2 mov rsi,[rbp+20h]
+0xdc7a4e6 rep movsb [rdi],[rsi]
+0xdc7a4e8 lea r8,[module+0x16bffbf0]
+0xdc7a4ef lea rsi,[rbp-18h]
+0xdc7a4f3 mov rcx,rsi
+0xdc7a4f6 mov rdx,rax
+0xdc7a4f9 call +0x400b9b5
+0xdc7a4fe lea rdi,[rbp-58h]
+0xdc7a502 mov rcx,rdi
+0xdc7a505 mov rdx,rsi
+0xdc7a508 call +0xb03cc12
+0xdc7a50d mov rcx,rbx
+0xdc7a510 mov rdx,rdi
+0xdc7a513 mov r8,r14
+0xdc7a516 call +0xb0144b3
+0xdc7a51b mov rax,rbx
+0xdc7a51e add rsp,0B0h
+0xdc7a525 pop rbx
+0xdc7a526 pop rdi
+0xdc7a527 pop rsi
+0xdc7a528 pop r14
+0xdc7a52a pop rbp
+0xdc7a52b ret
```

The only semantic difference visible from the stream conversion is the static metadata pointer, now 0x16bffbf0. Read its first four words to identify the user operation method; do not assume the method pointer before reading.

## Fifth downstream inspection

### Stream volume dispatcher

No function bounds were returned for 0x31cadc4. Its two terminal jumps delimit the short dispatcher. Normalized disassembly:

```asm
+0x31cadc4 mov rax,rdx
+0x31cadc7 mov dl,[rsp+28h]
+0x31cadcb test r8b,r8b
+0x31cadce je +0x31cadd8
+0x31cadd0 mov r8,rax
+0x31cadd3 jmp +0x5b7b5a0
+0x31cadd8 mov r8,rax
+0x31caddb jmp +0x5b79dc0
```

Reorders the original RDX argument into R8 and the fifth argument into DL. R8B selects between two tail targets. XMM3 remains untouched, so the f32 is forwarded unchanged in this dispatcher. Exact meanings of the flags and destination context are not established. The neighboring function beginning 0x31cade0 is not part of this dispatcher.

### User operation vtable

Original 32 bytes from 0x16bffbf0:

```text
80 c3 0b 08 f7 7f 00 00 48 00 00 00 00 00 00 00 08 00 00 00 00 00 00 00 a0 26 10 08 f7 7f 00 00
```

Decoded little-endian words: drop 0x7ff7080bc380 (RVA 0xdc6c380), size 72, alignment 8, method 0x7ff7081026a0 (RVA 0xdcb26a0). Same drop, size and alignment as the stream object; distinct operation method. This is strong structural evidence, not proof of identical semantics.

### Adjacent function, not the dispatcher

The additional user-supplied instructions beginning 0x31cade0 belong to a separate large function. They include a call to a getter-like function 0x31ca9f6, a call to the previously identified inverse wrapper 0x4ae3be9 at 0x31caf7e, and conditional processing of its result. At 0x31cafc2, DIVSS uses the shared f32 200 constant at 0x130200f4. This is consistent with a UI/read-side normalization path; it is not evidence that the actual stream gain setter caps values at 200. No complete bounds or semantic verification of this adjacent function yet. Retain the lead for future UI/persistence investigation but do not follow it as the write path.

## Sixth downstream inspection: shared user/stream clamp

Source: developer-supplied 581-line disassembly of user operation and both setter candidates, 2026-12-04, build 2383.

### User operation

Bounds: [0xdcb26a0, 0xdcb27da). The state machine copies the capture at +0x18 to +0x38, then invokes the same destination as the zero-flag stream dispatcher branch.

```asm
+0xdcb26e3 mov rax,[rcx+18h]
+0xdcb26e7 mov [rcx+38h],rax
...
+0xdcb2709 lea rax,[rcx+30h]
+0xdcb270d mov dl,[rcx+3Dh]
+0xdcb2710 mov r8,[rcx+28h]
+0xdcb2714 movss xmm3,[rcx+38h]
+0xdcb2719 mov [rbp+0B0h],rax
+0xdcb2720 mov rcx,rax
+0xdcb2723 call +0x5b79dc0
```

User and stream zero-flag path converge at 0x5b79dc0. The nonzero stream path goes to 0x5b7b5a0. Both save the incoming XMM3 value in XMM6 before processing.

### Confirmed upper clamp

A: bounds [0x5b7b5a0, 0x5b7bb08).

```asm
+0x5b7b5cd movaps xmm6,xmm3
...
+0x5b7b6e7 test r15b,r15b
+0x5b7b6ea jne +0x5b7ba2b
+0x5b7b6f0 xorps xmm1,xmm1
+0x5b7b6f3 xorps xmm0,xmm0
+0x5b7b6f6 maxss xmm0,xmm6
+0x5b7b6fa movss xmm6,[module+0x130200f4]
+0x5b7b702 minss xmm6,xmm0
```

B: bounds [0x5b79dc0, 0x5b7a4ef).

```asm
+0x5b79ded movaps xmm6,xmm3
...
+0x5b79f07 test r15b,r15b
+0x5b79f0a jne +0x5b7a3b3
+0x5b79f10 xorps xmm1,xmm1
+0x5b79f13 xorps xmm0,xmm0
+0x5b79f16 maxss xmm0,xmm6
+0x5b79f1a movss xmm6,[module+0x130200f4]
+0x5b79f22 minss xmm6,xmm0
```

The referenced shared constant 0x130200f4 was previously read as f32 200.0. On the shown non-skipped paths, for ordinary finite values, this computes min(max(volume, 0), 200). User 400 -> forward 794.3282 -> predicted 200 after this clamp. This explains the previously reported plateau, but is a static deduction, not an actual post-clamp trace or PCM measurement. The early bypass branches have not yet been classified.

Both setters then compute inverse-like math on the clamped value and conditionally substitute another value when the resulting coordinate is within a threshold of a reference. A uses f64 at 0x15ae6ab0 and f32 at 0x13033f40; B uses f64 at 0x130f6880 and f32 at 0x13017a54. Constants and meaning of the substitution need verification. Do not remove these branches indiscriminately.

### Downstream handling still unresolved

Both setters place the resulting XMM6 into a local f32, take a pointer to it and invoke 0x58139b0 followed by 0x5decc90. These may update local state or emit a change; semantics not established.

Near the end of the supplied excerpts:

```asm
+0x5b7ba04 call +0x5b78950
+0x5b7ba09 mov [rsp+28h],bl
+0x5b7ba0d movss [rsp+20h],xmm6
+0x5b7ba13 lea r8,[module+0x15b0cd80]
+0x5b7ba1a mov r9d,6
+0x5b7ba20 mov rcx,rdi
...
+0x5b7a233 call +0x5b77810
+0x5b7a238 movzx eax,byte ptr [rbp+5B7h]
+0x5b7a23f mov [rsp+28h],al
+0x5b7a243 movss [rsp+20h],xmm6
+0x5b7a249 lea r8,[module+0x15ae8698]
```

The 250-instruction cap stopped both excerpts before their final calls. Do not infer the final destination or ABI from this truncated output. The stack argument is an attractive candidate for post-clamp instrumentation once the full call is known.

## Seventh downstream inspection: clamp output and snap constants

Developer-supplied bounded tails and original static bytes, build 2383.

### Constants

| RVA | Raw little-endian bytes | Decoded |
| --- | --- | --- |
| 0x130200f4 | 00 00 48 43 | f32 200 |
| 0x15ae6ab0 | 4b e9 7e 6a 06 1a 4b 40 | f64 54.20332080075112 |
| 0x13033f40 | 00 00 90 41 | f32 18 |
| 0x130f6880 | 00 00 00 00 00 00 59 40 | f64 100 |
| 0x13017a54 | 00 00 c8 42 | f32 100 |

The earlier comparison/substitution code is consistent with snap-to-reference behavior: A snaps to 18 when the inverse coordinate is within 1 of 54.20332080075112; B snaps to 100 near inverse coordinate 100. The observed v4 inverse event 18 -> 54.2033 corroborates the A reference. Preserve this stock behavior. These constants are not additional upper caps.

### Common post-clamp call

```asm
+0x5b7ba04 call +0x5b78950
+0x5b7ba09 mov [rsp+28h],bl
+0x5b7ba0d movss [rsp+20h],xmm6
+0x5b7ba13 lea r8,[module+0x15b0cd80]
+0x5b7ba1a mov r9d,6
+0x5b7ba20 mov rcx,rdi
+0x5b7ba23 mov rdx,rsi
+0x5b7ba26 call +0x5b7b1c0
+0x5b7ba2b movaps xmm6,[rbp+5B0h]
...
+0x5b7ba45 ret

+0x5b7a233 call +0x5b77810
+0x5b7a238 movzx eax,byte ptr [rbp+5B7h]
+0x5b7a23f mov [rsp+28h],al
+0x5b7a243 movss [rsp+20h],xmm6
+0x5b7a249 lea r8,[module+0x15ae8698]
+0x5b7a250 mov r9d,7
+0x5b7a256 mov rcx,rdi
+0x5b7a259 mov rdx,rsi
+0x5b7a25c call +0x5b7b1c0
```

Both setters pass the post-clamp f32 as fifth argument (caller RSP+0x20, callee entry RSP+0x28) and a byte as sixth argument. RCX/RDX carry original context and target-like value; R8/R9 look like a static pointer/length pair (6 and 7 respectively), not yet decoded. Their roles are not established. The early bypass branches in A/B jump directly to their respective epilogues at 0x5b7ba2b / 0x5b7a3b3, skipping clamp and these calls.

### Additional B-only post-clamp consumer

```asm
+0x5b7a390 movss [rsp+28h],xmm6
+0x5b7a396 mov [rsp+20h],r14b
+0x5b7a39b lea rdx,[module+0x15b0d640]
+0x5b7a3a2 mov r8d,4
+0x5b7a3a8 mov rcx,rdi
+0x5b7a3ab mov r9,rsi
+0x5b7a3ae call +0x5c6e0e0
+0x5b7a3b3 movaps xmm6,[rbp+5C0h]
...
+0x5b7a3cd ret
```

This path is conditional; it follows locking/state lookup and a helper returning a value captured in R14D. It forwards the processed float as sixth argument, not fifth. Do not equate it with a sync path or a gain path until the callee and static metadata have been inspected. The rest of the supplied tails contain recovery/error branches and epilogues.

## Eighth downstream inspection: context labels and deferred update

Developer-supplied 374-line output, build 2383, 2026-12-04.

### Confirmed static labels

| Call site | String RVA | Length | Value |
| --- | --- | ---: | --- |
| 0x5b7ba26 (A) | 0x15b0cd80 | 6 | stream |
| 0x5b7a25c (B) | 0x15ae8698 | 7 | default |
| 0x5b7a3ae (conditional B) | 0x15b0d640 | 4 | user |

These are context labels, not proof of network or local audio semantics.

### Common post-clamp consumer

Bounds: [0x5b7b1c0, 0x5b7b471). Selected instructions from the supplied disassembly, absolute operands normalized:

```asm
+0x5b7b1e3 mov rbx,r9
+0x5b7b1e6 mov r12,r8
+0x5b7b1e9 mov r14,rdx
+0x5b7b1ec mov rsi,rcx
+0x5b7b1ef call +0x5884a90
+0x5b7b1f4 mov r15,rax
...
+0x5b7b20f movzx eax,byte ptr [rbp+0D8h]
+0x5b7b216 movss xmm0,[rbp+0D0h]
+0x5b7b21e mov r13,[r15+18h]
+0x5b7b222 inc r13
+0x5b7b225 mov [r15+18h],r13
+0x5b7b229 mov [r15+20h],r12
+0x5b7b22d mov [r15+28h],rbx
+0x5b7b231 mov [r15+30h],r14
+0x5b7b235 movss [r15+38h],xmm0
+0x5b7b23b mov [r15+3Ch],al
...
+0x5b7b260 mov qword ptr [rbp-50h],0
+0x5b7b268 mov dword ptr [rbp-48h],11E1A300h
...
+0x5b7b2d7 add rax,12Ch
...
+0x5b7b351 mov [rbp-38h],r13
...
+0x5b7b35e mov ecx,38h
+0x5b7b363 mov edx,8
...
+0x5b7b395 lea rcx,[module+0x15b0cd68]
+0x5b7b39c mov [rsp+28h],rcx
+0x5b7b3a1 mov qword ptr [rsp+20h],0
+0x5b7b3aa lea r9,[module+0x15b0cd48]
+0x5b7b3b1 mov rcx,rsi
+0x5b7b3b4 xor edx,edx
+0x5b7b3b6 mov r8,rax
+0x5b7b3b9 call +0x5889c30
```

The consumer stores context pointer and length at +0x20/+0x28, target-like value at +0x30, f32 at +0x38, and a byte flag at +0x3c, under a lock. A monotonically incremented counter is captured in a newly allocated 56-byte task-like object. The constants 0x11e1a300 (300,000,000) and 0x12c (300) are consistent with a 300-ms delay in nanosecond and millisecond representations. Together these suggest deferred/debounced updates. Timer units, task identity, cancellation behavior and destination have not yet been verified; the code is not proof of settings synchronization. No upper clamp visible in the inspected consumer itself.

### Conditional B consumer

Bounds: [0x5c6e0e0, 0x5c6e3fe). Selected instructions:

```asm
+0x5c6e107 mov [rbp-40h],r9
+0x5c6e10b mov rbx,r8
+0x5c6e10e mov r14,rdx
+0x5c6e111 mov rsi,rcx
+0x5c6e114 movss xmm6,[rbp+0A8h]
+0x5c6e11c movzx edi,byte ptr [rbp+0A0h]
...
+0x5c6e2bf mov [rbp-10h],r14
+0x5c6e2c3 mov [rbp-8],rbx
+0x5c6e2c7 mov rax,[rbp-40h]
+0x5c6e2cb mov [rbp],rax
+0x5c6e2cf mov [rbp+0Ch],dil
+0x5c6e2d3 movss [rbp+8],xmm6
+0x5c6e2d8 mov rax,[rbp+10h]
+0x5c6e2dc lea rcx,[rax+1300h]
+0x5c6e2e3 mov rdx,[rbp-28h]
+0x5c6e2e7 mov [rsp+30h],r12
+0x5c6e2ec mov [rsp+28h],r13
+0x5c6e2f1 mov rax,[rbp-38h]
+0x5c6e2f5 mov [rsp+20h],rax
+0x5c6e2fa mov r9,r15
+0x5c6e2fd call +0xbe2b1f0
...
+0x5c6e330 call +0x5c742b0
```

Packs a 32-byte local record with label pointer/length, target-like value, f32 at +0x18 relative to the record at rbp-0x10, and byte at +0x1c. Passes its address as sixth argument to 0xbe2b1f0 under a lock. No upper clamp identified in this packing path. The destination's role is not yet known.

### Research decision

Avoid spending more iterations on generic scheduling/locking functions. Inspect the two setter-specific calls immediately preceding the common deferred consumer (0x5b77810, 0x5b78950), and inspect the deferred task metadata 0x15b0cd48. If it is a trait table, recover the execution method. This should distinguish the immediate volume path from the deferred path before making any change. An additional lead is 0xbe2b1f0. Do not treat label names as proof of semantics.

## Ninth downstream inspection: immediate path and deferred task table

Developer-supplied DevTools output on build 2383, 2026-12-04. Selected original instructions, normalized to RVAs.

### A immediate path (stream)

Bounds: [0x5b78950, 0x5b78b95). Takes context and target-like value, obtains a collection through 0x8164970 while holding a lock at context+0x1d78, then iterates records of size 0xd8 (216 bytes).

```asm
+0x5b789f2 call +0x8164970
...
+0x5b78a18 mov r12,[rbp+88h]
+0x5b78a1f imul r15,[rbp+90h],0D8h
+0x5b78a2a add r15,r12
...
+0x5b78a70 lea rax,[rdx+0D8h]
+0x5b78a77 mov r13,rax
+0x5b78a7a mov [rbp+0A0h],rax
+0x5b78a81 mov rax,[rdx]
+0x5b78a84 cmp rax,0FFFFFFFFFFFFFFFFh
+0x5b78a88 je +0x5b78ac6
...
+0x5b78a9b call +0x12c842d0
+0x5b78aa1 mov rcx,rdi
+0x5b78aa4 mov rdx,r14
+0x5b78aa7 mov r8,rsi
+0x5b78aaa call +0x5b79930
```

The loop passes context, a copied record and the original target-like argument to 0x5b79930. No direct f32 parameter from setter A is visible; the called handler is the next stream-specific lead. It is not yet a proven audio-engine boundary.

### B immediate path (default/user)

Bounds: [0x5b77810, 0x5b77a0b).

```asm
+0x5b77839 mov rdi,rdx
+0x5b7783c mov rsi,rcx
+0x5b7783f mov [rbp+278h],rdx
+0x5b77846 lea r8,[module+0x15b0cb58]
+0x5b7784d lea rdx,[rbp+278h]
+0x5b77854 call +0x577fc40
+0x5b77859 mov ebx,eax
+0x5b7785b movaps xmm6,xmm0
...
+0x5b77897 call +0x5f03900
...
+0x5b778f4 mov [rbp+80h],r14
+0x5b778fb mov [rbp+158h],rdi
+0x5b77902 and bl,1
+0x5b77905 mov [rbp+26Ch],bl
+0x5b7790b movss [rbp+268h],xmm6
+0x5b77913 mov byte ptr [rbp+26Dh],0
...
+0x5b7791f mov ecx,1F0h
+0x5b77924 mov edx,8
...
+0x5b7793a lea rdx,[rbp+80h]
+0x5b77941 mov r8d,1F0h
...
+0x5b7794f lea rax,[module+0x15b0cb90]
+0x5b77956 mov [rsp+28h],rax
+0x5b7795b mov qword ptr [rsp+20h],0
+0x5b77964 lea r9,[module+0x15b0cb70]
+0x5b7796b mov rcx,rsi
+0x5b7796e mov dl,1
+0x5b77970 mov r8,rdi
+0x5b77973 call +0x5889c30
```

The f32-like result in XMM0 of 0x577fc40 and flag-like EAX result are captured into a 496-byte object; float at +0x1e8, flag at +0x1ec, target-like value at +0xd8, state byte at +0x1ed. The object starts at rbp+0x80 before being copied. The getter-like call takes context, pointer to target-like value, and static metadata 0x15b0cb58. The immediate path therefore does not directly consume the setter's XMM6; it obtains a new value through a separate function. Its meaning and whether it returns the clamped local volume need inspection. Candidate task metadata 0x15b0cb70 is not yet decoded.

### Deferred task table

Original 32 bytes at 0x15b0cd48:

```text
70 fd d5 ff f6 7f 00 00 38 00 00 00 00 00 00 00 08 00 00 00 00 00 00 00 20 05 e9 ff f6 7f 00 00
```

Decoded: candidate drop 0x590fd70, size 56, alignment 8, candidate method 0x5a40520. Size matches the preceding allocation at 0x5b7b368. Method identity and deferred destination not yet proven. The immediate and deferred paths use the same generic construction helper 0x5889c30 with different metadata and different DL values (1 versus 0); the meaning of that flag is unknown.

## Tenth downstream inspection: deferred telemetry and immediate volume tasks

Developer-supplied 592-line DevTools output on build 2383, 2026-12-04. Selected original instructions, normalized to RVAs.

### B getter wrapper

Bounds: [0x577fc40, 0x577fdb9).

```asm
+0x577fc5b mov rbx,rdx
+0x577fc5e mov rax,[rcx]
+0x577fc61 mov rdx,[rax+6E8h]
+0x577fc68 add rdx,10h
+0x577fc6c lea rcx,[rbp-38h]
+0x577fc70 call +0x60ad690
+0x577fc75 mov rsi,[rbp-38h]
+0x577fc79 lea rdi,[rsi+10h]
+0x577fc7d mov r14,[rbx]
+0x577fc80 mov rcx,rdi
+0x577fc83 mov rdx,r14
+0x577fc86 call +0x6aea3a0
+0x577fc8b nop
+0x577fc8c mov bl,al
+0x577fc8e mov rcx,rdi
+0x577fc91 mov rdx,r14
+0x577fc94 call +0x6aeb1a0
+0x577fc99 nop
+0x577fc9a movaps xmm6,xmm0
...
+0x577fd67 mov eax,ebx
+0x577fd69 movaps xmm0,xmm6
+0x577fd6c movaps xmm6,[rbp-10h]
```

This wrapper obtains the state context, dereferences the target-like argument, calls the flag-like getter 0x6aea3a0 and float getter 0x6aeb1a0, and returns both in EAX and XMM0. This observed internal ABI must not be replaced with a guessed ordinary C struct-return signature. Whether the underlying float getter returns stored volume without further normalization remains to be determined. Prefer tracing a simple float-returning call edge or the immediate task's captured f32 instead of hooking the dual-register return wrapper.

### Deferred method and telemetry correlation

Bounds: [0x5a40520, 0x5a409d6). Async state dispatch via byte +0x30. Initial call 0x5270350 appears to poll a nested object (timer identity not confirmed). It later calls the same state accessor 0x5884a90 as the producer.

```asm
+0x5a40629 call +0x5884a90
...
+0x5a4064e mov rax,[r12+18h]
+0x5a40653 mov rcx,[rbp+78h]
+0x5a40657 cmp rax,[rcx+18h]
+0x5a4065b jne +0x5a4072c
+0x5a40661 mov r14,[r12+20h]
+0x5a40666 mov rdi,[r12+28h]
+0x5a4066b mov r13,[r12+30h]
+0x5a40670 movss xmm6,[r12+38h]
+0x5a40677 movzx esi,byte ptr [r12+3Ch]
+0x5a4067d mov byte ptr [r12+3Ch],2
...
+0x5a406a8 cmp sil,2
+0x5a406ac je +0x5a408b5
...
+0x5a40819 cvtss2sd xmm0,xmm6
+0x5a4081d movq rax,xmm0
+0x5a40822 mov rcx,7FFFFFFFFFFFFFFFh
+0x5a4082c and rcx,rax
+0x5a4082f mov rax,7FF0000000000000h
+0x5a40839 xor edx,edx
+0x5a4083b cmp rcx,rax
+0x5a4083e setl dl
...
+0x5a40879 mov [rbp-18h],rdx
+0x5a4087d movsd [rbp-10h],xmm0
...
+0x5a40891 lea rcx,[rax+88h]
+0x5a40898 lea r8,[rbp-28h]
+0x5a4089c mov edx,esi
+0x5a4089e call +0x6551d80
```

The counter comparison at 0x5a40657 skips superseded operations; flag 2 also bypasses event construction. This supports the previously inferred debounce. The float is widened to f64 and accompanied by a finite-value indicator before being packaged.

Crucially, the call target 0x6551d80 matches the earlier string-search result for user_volume_setting_updated (references 0x6551da5 and 0x6551dfd; see DISCOVERY_INDEX.md). This is strong static evidence that the deferred path emits a volume telemetry event. It is not proof that all storage/sync side effects are absent, or that the event is transmitted over a particular network route. The separate conditional B consumer remains unresolved. Leave the deferred path unchanged for the first local-gain experiment.

### A immediate handler

Bounds: [0x5b79930, 0x5b79c7f).

```asm
+0x5b79983 mov r15,[rbp-50h]
+0x5b79987 lea rcx,[r15+10h]
+0x5b7998b mov rdx,rdi
+0x5b7998e call +0x6af0130
+0x5b79993 nop
+0x5b79994 mov r14d,eax
...
+0x5b79a83 mov r12,[rbp-50h]
+0x5b79a87 lea rcx,[r12+10h]
+0x5b79a8c mov rdx,rdi
+0x5b79a8f call +0x6af1680
+0x5b79a94 nop
+0x5b79a95 movaps xmm6,xmm0
...
+0x5b79b4e call +0x5f03900
+0x5b79b53 mov [rbp+88h],rdi
+0x5b79b5a mov [rbp+19Ch],r14b
+0x5b79b61 movss [rbp+198h],xmm6
+0x5b79b69 mov byte ptr [rbp+19Dh],0
...
+0x5b79b75 mov ecx,1F0h
+0x5b79b7a mov edx,8
...
+0x5b79bb3 lea r9,[module+0x15b0ccc8]
+0x5b79bba mov rcx,rsi
+0x5b79bbd mov dl,1
+0x5b79bbf mov r8,rdi
+0x5b79bc2 call +0x5889c30
```

A obtains flag and float through separate getters 0x6af0130 and 0x6af1680. Its 496-byte capture starts at rbp-0x50, so target-like value is at +0xd8, float at +0x1e8, flag at +0x1ec and state byte at +0x1ed. These offsets match B. The table at 0x15b0ccc8 is a candidate for the A execution method, not yet read.

### B immediate task table

Original 32 bytes at 0x15b0cb70:

```text
c0 f4 d5 ff f6 7f 00 00 f0 01 00 00 00 00 00 00 08 00 00 00 00 00 00 00 20 ef e8 ff f6 7f 00 00
```

Decoded drop 0x590f4c0, size 496, alignment 8, method 0x5a3ef20. Size matches allocation. Its method is the next user-side execution lead.

## Eleventh downstream inspection: native keyed volume maps and nested audio task

Developer-supplied DevTools output on build 2383, 2026-12-04. The addresses below are build-specific evidence. No new dynamic measurements or runtime modifications were made.

### Native volume lookups

User/default lookup bounds: [0x6aeb1a0, 0x6aeb2dc).
Stream lookup bounds: [0x6af1680, 0x6af17bc).

Both have the same recognizable hash-table lookup shape: hash a 64-bit target-like key through 0x8569f20, derive a seven-bit fingerprint, probe 16 control bytes with PCMPEQB and PMOVMSKB, use TZCNT to select candidate buckets, compare candidate keys via 0xcfef90, and return a float directly from the matching record. This is consistent with a Rust hashbrown/SwissTable-like layout; exact Rust type and key semantics have not been independently established.

| Field / operation | User/default | Stream |
| --- | --- | --- |
| Default f32 load | 0x6aeb1c8 | 0x6af16a8 |
| Default constant | 0x13017a54 (100) | 0x13033f40 (18) |
| Initial shared null/empty guard | context+0x810 | context+0x810 |
| Map control pointer | context+0x810 | context+0x840 |
| Bucket mask | context+0x818 | context+0x848 |
| Tested nonzero field | context+0x828 | context+0x858 |
| Hash state-like field | context+0x830 | context+0x860 |
| Record stride | 24 | 24 |
| Float load | 0x6aeb2ae | 0x6af178e |

Important: stream also checks context+0x810 before consulting its own map at +0x840. Do not silently normalize this asymmetry or infer that the stream lookup has an independent initial guard. The field at +0x828/+0x858 is consistent with an occupancy/count field but exact meaning remains unverified.

Selected original instructions (absolute operands normalized):

```asm
; User
+0x6aeb1c8 movss xmm6,[module+0x13017a54]
+0x6aeb1d0 cmp qword ptr [rcx+810h],0
+0x6aeb1d8 je +0x6aeb2b3
+0x6aeb1de mov [rsp+28h],rdx
+0x6aeb1e3 cmp qword ptr [rcx+828h],0
+0x6aeb1eb je +0x6aeb2b3
+0x6aeb1f1 lea rax,[rcx+830h]
...
+0x6aeb206 call +0x8569f20
+0x6aeb20b mov rcx,rax
+0x6aeb20e shr rcx,39h
+0x6aeb212 mov rdi,[rbx+810h]
+0x6aeb219 mov rbx,[rbx+818h]
...
+0x6aeb243 movdqa xmm0,xmm9
+0x6aeb248 pcmpeqb xmm0,xmm7
+0x6aeb24c pmovmskb r15d,xmm0
...
+0x6aeb256 tzcnt ecx,r15d
...
+0x6aeb264 neg rcx
+0x6aeb267 lea r13,[rcx+rcx*2]
+0x6aeb26b lea rdx,[rdi+r13*8]
+0x6aeb26f add rdx,0FFFFFFFFFFFFFFE8h
+0x6aeb273 mov rcx,rsi
+0x6aeb276 call +0xcfef90
...
+0x6aeb2aa lea rax,[rdi+r13*8]
+0x6aeb2ae movss xmm6,[rax-8]
+0x6aeb2b3 movaps xmm0,xmm6

; Stream
+0x6af16a8 movss xmm6,[module+0x13033f40]
+0x6af16b0 cmp qword ptr [rcx+810h],0
+0x6af16b8 je +0x6af1793
+0x6af16be mov [rsp+28h],rdx
+0x6af16c3 cmp qword ptr [rcx+858h],0
+0x6af16cb je +0x6af1793
+0x6af16d1 lea rax,[rcx+860h]
...
+0x6af16e6 call +0x8569f20
+0x6af16eb mov rcx,rax
+0x6af16ee shr rcx,39h
+0x6af16f2 mov rdi,[rbx+840h]
+0x6af16f9 mov rbx,[rbx+848h]
...
+0x6af1723 movdqa xmm0,xmm9
+0x6af1728 pcmpeqb xmm0,xmm7
+0x6af172c pmovmskb r15d,xmm0
...
+0x6af1736 tzcnt ecx,r15d
...
+0x6af1744 neg rcx
+0x6af1747 lea r13,[rcx+rcx*2]
+0x6af174b lea rdx,[rdi+r13*8]
+0x6af174f add rdx,0FFFFFFFFFFFFFFE8h
+0x6af1753 mov rcx,rsi
+0x6af1756 call +0xcfef90
...
+0x6af178a lea rax,[rdi+r13*8]
+0x6af178e movss xmm6,[rax-8]
+0x6af1793 movaps xmm0,xmm6
```

The candidate record starts at bucket end minus 24; f32 is read at bucket end minus 8 (record+0x10). Neither full lookup contains a numeric clamp on its result. For the inspected paths the return is the matching stored float or the default. This is direct static evidence of distinct native per-key volume maps. It does not establish that the map write path accepts above-stock values, that these maps are serialized without clamping, or that their contents survive sync/reconnect/restart. Do not directly manipulate hash-table buckets; use the validated native state/update path.

### Immediate B operation

Bounds: [0x5a3ef20, 0x5a3f0fe). Selected instructions:

```asm
+0x5a3ef3a mov rsi,rdx
+0x5a3ef3d movzx eax,byte ptr [rcx+1EDh]
...
+0x5a3ef58 add rcx,0D8h
...
+0x5a3ef96 call +0x6c8cbc0
...
+0x5a3efb4 mov rcx,[rbp+40h]
+0x5a3efb8 movzx edx,byte ptr [rcx+1ECh]
+0x5a3efbf movss xmm1,[rcx+1E8h]
+0x5a3efc7 movups [rcx+0E0h],xmm0
+0x5a3efce mov [rcx+0F0h],rax
+0x5a3efd5 mov [rcx+0F8h],rcx
+0x5a3efdc movss [rcx+1E0h],xmm1
+0x5a3efe4 mov [rcx+1E4h],dl
+0x5a3efea mov byte ptr [rcx+1E5h],0
+0x5a3eff1 lea rdx,[rcx+0E0h]
+0x5a3eff8 lea rcx,[rbp-8]
+0x5a3effc mov [rbp+30h],rdx
+0x5a3f000 mov r8,rsi
+0x5a3f003 call +0x59cbf70
+0x5a3f008 nop
+0x5a3f009 movzx ebx,byte ptr [rbp-8]
+0x5a3f00d cmp bl,0FEh
```

The outer task moves captured f32 from +0x1e8 to +0x1e0, accompanying flag from +0x1ec to +0x1e4, then calls the nested method with a pointer to the subobject at +0xe0. Relative to that subobject the float is at +0x100, flag +0x104 and state byte +0x105. The value is not arithmetically modified here. The call looks like a nested async operation with output pointer, subobject pointer and poll context; ABI and engine destination still need verification. No inference that the numeric value is already PCM gain.

### Immediate A task vtable

Original 32 bytes from 0x15b0ccc8:

```text
c0 f4 d5 ff f6 7f 00 00 f0 01 00 00 00 00 00 00 08 00 00 00 00 00 00 00 50 02 e9 ff f6 7f 00 00
```

Decoded: drop 0x590f4c0, size 496, alignment 8, method 0x5a40250. Drop, size and alignment match B; different method. Compare A execution against B and see whether they converge on 0x59cbf70 or distinct nested methods.

## Twelfth downstream inspection: shared command construction and state-update wrapper

Developer-supplied DevTools output on build 2383, 2026-12-04. Selected original instructions, normalized to RVAs.

### A immediate method converges with B

Bounds: [0x5a40250, 0x5a4042e). The A task uses the same captured offsets, nested-object layout and nested callee as the previously inspected B method.

```asm
+0x5a4026d movzx eax,byte ptr [rcx+1EDh]
...
+0x5a402e4 mov rcx,[rbp+40h]
+0x5a402e8 movzx edx,byte ptr [rcx+1ECh]
+0x5a402ef movss xmm1,[rcx+1E8h]
+0x5a402f7 movups [rcx+0E0h],xmm0
+0x5a402fe mov [rcx+0F0h],rax
+0x5a40305 mov [rcx+0F8h],rcx
+0x5a4030c movss [rcx+1E0h],xmm1
+0x5a40314 mov [rcx+1E4h],dl
+0x5a4031a mov byte ptr [rcx+1E5h],0
+0x5a40321 lea rdx,[rcx+0E0h]
+0x5a40328 lea rcx,[rbp-8]
+0x5a4032c mov [rbp+30h],rdx
+0x5a40330 mov r8,rsi
+0x5a40333 call +0x59cbf70
```

A and B are statically confirmed to call 0x59cbf70 (A site 0x5a40333, B site 0x5a3f003). One common downstream operation can now be investigated rather than repeating the analysis for each outer task.

### Shared nested method

Bounds: [0x59cbf70, 0x59cc050).

```asm
+0x59cbf84 mov rsi,rcx
+0x59cbf87 movzx eax,byte ptr [rdx+105h]
+0x59cbf8e lea rcx,[module+0x15b2ea74]
+0x59cbf95 movsxd rax,[rcx+rax*4]
+0x59cbf99 add rax,rcx
+0x59cbf9c jmp rax
+0x59cbf9e mov rax,[rdx+18h]
+0x59cbfa2 movzx ecx,byte ptr [rdx+104h]
+0x59cbfa9 movss xmm0,[rdx+100h]
+0x59cbfb1 mov byte ptr [rdx+20h],27h
+0x59cbfb5 mov [rdx+21h],cl
+0x59cbfb8 movss [rdx+24h],xmm0
+0x59cbfbd movups xmm0,[rdx]
+0x59cbfc0 movups [rdx+28h],xmm0
+0x59cbfc4 mov rcx,[rdx+10h]
+0x59cbfc8 mov [rdx+38h],rcx
+0x59cbfcc mov [rdx+78h],rax
+0x59cbfd0 mov byte ptr [rdx+0F8h],0
+0x59cbfd7 mov [rbp-10h],rdx
+0x59cbfdb add rdx,20h
+0x59cbfdf mov rcx,rsi
+0x59cbfe2 mov [rbp-18h],rdx
+0x59cbfe6 call +0x5a39af0
+0x59cbfeb nop
+0x59cbfec mov bl,3
+0x59cbfee cmp byte ptr [rsi],0FEh
```

The normal initialization branch copies the float from +0x100 to +0x24 of the nested object. It places tag 0x27 at +0x20, a byte from +0x104 at +0x21, and passes the subobject at +0x20 to 0x5a39af0. Therefore the next callee receives a command-like object with tag +0, flag +1, f32 +4. The tag is consistent with a Rust enum discriminant; its named variant and ultimate receiver are not yet established. No arithmetic on the float in the shown method. Further branches handle the state machine and cleanup; do not reinitialize a resumed operation or assume all entry states contain the same live fields.

### State-update candidate

Bounds: [0x58139b0, 0x5813be6).

```asm
+0x58139d3 mov rdi,r9
+0x58139d6 mov rbx,r8
+0x58139d9 mov r14,rdx
+0x58139dc mov rsi,rcx
+0x58139df mov r13,[rbp+0C8h]
+0x58139e6 mov r15,[rdx]
...
+0x5813a11 mov r15,[r15+6E8h]
+0x5813a18 lea r12,[r15+10h]
+0x5813a1c lea rcx,[rbp-30h]
+0x5813a20 mov rdx,r12
+0x5813a23 mov r8b,2
+0x5813a26 mov r9,r13
+0x5813a29 call +0x6040ab0
...
+0x5813a79 mov r12,[rbp+0C0h]
...
+0x5813b1a mov rdx,[rbp-18h]
+0x5813b1e add rdx,10h
+0x5813b22 mov rax,[r12]
+0x5813b26 mov r9,[r12+8]
+0x5813b2b mov r8d,[rax]
+0x5813b2e mov rax,[r12+10h]
+0x5813b33 mov byte ptr [rbp+4Fh],1
+0x5813b37 mov [rsp+20h],rax
+0x5813b3c lea rcx,[rbp+10h]
+0x5813b40 call +0x62476f0
...
+0x5813b75 lea rdx,[rbp+10h]
+0x5813b79 mov rcx,r14
+0x5813b7c mov r8,rbx
+0x5813b7f mov r9,rdi
+0x5813b82 call +0x5c24120
```

This function obtains and locks a state context, builds a wrapper and unpacks fields of its fifth argument before calling 0x62476f0. It is consistent with a generic state-update wrapper; no direct map-volume write has been identified in its body. The earlier setters construct a descriptor with 0x1e and pointers to a captured target and clamped float, together with distinct static metadata at 0x15ae76a8 (A) / 0x15ae7600 (B). The exact descriptor ABI and metadata type are unresolved. Inspect the callback dispatch and metadata instead of tracing generic lock machinery. Do not equate the event/descriptor tag 0x1e with the immediate command-like tag 0x27.

## Thirteenth downstream inspection: state callback ABI and shared command handoff

Developer-supplied DevTools output on build 2383, 2026-12-04.

### Shared command consumer

Bounds: [0x5a39af0, 0x5a39f2a). This is another asynchronous state machine, dispatching on byte +0xd8 of its second argument. Selected instructions:

```asm
+0x5a39b18 movzx eax,byte ptr [rdx+0D8h]
...
+0x5a39b39 mov rcx,rdx
+0x5a39b3c mov rdx,[rdx+58h]
+0x5a39b40 mov rax,[rcx+50h]
+0x5a39b44 mov [rbp+70h],rax
+0x5a39b48 movups xmm0,[rcx+40h]
+0x5a39b4c movaps [rbp+60h],xmm0
+0x5a39b50 movups xmm0,[rcx]
+0x5a39b53 movups xmm1,[rcx+10h]
+0x5a39b57 movups xmm2,[rcx+20h]
+0x5a39b5b movups xmm3,[rcx+30h]
+0x5a39b5f movaps [rbp+50h],xmm3
+0x5a39b63 movaps [rbp+40h],xmm2
+0x5a39b67 movaps [rbp+30h],xmm1
+0x5a39b6b movaps [rbp+20h],xmm0
+0x5a39b6f lea rcx,[rbp+108h]
+0x5a39b76 lea r8,[rbp+20h]
+0x5a39b7a call +0xaf8a65b
```

The initialization path copies 88 bytes beginning with the previously identified tag 0x27, flag and float to a stack buffer passed in R8. RDX is loaded from original object+0x58, RCX points at an output buffer. The float at command+4 is copied without modification along this edge. The call result is subsequently copied into a larger nested state; the rest of the method handles state transitions and cleanup, including call 0x5f7fea0 and result tags 0xfd/0xfe. No evidence yet that 0xaf8a65b is the final voice engine receiver. The command's named enum variant remains unknown.

### Setter state callback metadata

Original bytes, first 32 bytes of each table:

```text
A 0x15ae76a8:
00 00 00 00 00 00 00 00 08 00 00 00 00 00 00 00 08 00 00 00 00 00 00 00 10 c9 e1 ff f6 7f 00 00
B 0x15ae7600:
00 00 00 00 00 00 00 00 08 00 00 00 00 00 00 00 08 00 00 00 00 00 00 00 00 c2 e1 ff f6 7f 00 00
```

Both have a Rust vtable-like header: null drop pointer, size 8, alignment 8. The first method at +0x18 is A 0x59cc910 / B 0x59cc200. They are consistent with closures capturing a reference-sized value. Do not equate this first method with the actual invoked method.

### State update dispatch

Bounds: [0x62476f0, 0x62478f7).

```asm
+0x6247712 mov r15,r9
+0x6247715 mov ebx,r8d
+0x6247718 mov rdi,rdx
+0x624771b mov rsi,rcx
+0x624771e lea rcx,[rbp-50h]
+0x6247722 call +0x6aebee0
+0x6247727 lea r14,[rbp+560h]
...
+0x6247746 call +0xb969e0f
...
+0x6247793 mov rax,[rbp+0E60h]
+0x624779a mov rax,[rax+20h]
+0x624779e mov r8,[module+0x179ece00]
+0x62477a5 mov byte ptr [rbp+0DFFh],1
+0x62477ac mov rcx,r15
+0x62477af mov rdx,r14
+0x62477b2 call r8
+0x62477b5 nop
+0x62477b6 lea rdx,[rdi+810h]
+0x62477bd mov rax,[rdi+810h]
+0x62477c4 test rax,rax
+0x62477c7 cmove rdx,rax
+0x62477cb mov rax,[rbp+560h]
+0x62477d2 test rax,rax
+0x62477d5 cmove r14,rax
+0x62477d9 mov byte ptr [rbp+0DFFh],1
+0x62477e0 lea rcx,[rbp+0DC0h]
+0x62477e7 mov r8,r14
+0x62477ea call +0x75ff470
...
+0x624783e call +0x6aea4d0
...
+0x624789e call +0x6216440
```

RBP+0xe60 corresponds to the fifth argument (entry RSP+0x28). RAX loads its +0x20 method before an indirect call via the same global dispatch pointer used elsewhere in the binary. This is consistent with Control Flow Guard dispatch, not independently verified. RCX receives the capture pointer from incoming R9, RDX receives the temporary state-like object. The actual slot at +0x20 lies outside the 32-byte samples. Read at least 40 bytes, preferably 48, from each table before identifying the called method.

After the callback, code refers to the same context+0x810 region seen in the native volume getters, compares/processes two optional state-like pointers, then calls 0x75ff470 and 0x6aea4d0. This strengthens the connection to native state updates. Their exact semantics (copy/diff/commit/notifications) are not proven. The function itself has no direct identifiable f32 write to a volume bucket. Inspect the callback first, not all generic state-management helpers.

## Fourteenth downstream inspection: shared state mutation candidate

Developer-supplied DevTools output on build 2383, 2026-12-04.

### Callback tables

Original 48-byte reads:

```text
A 0x15ae76a8:
00 00 00 00 00 00 00 00 08 00 00 00 00 00 00 00 08 00 00 00 00 00 00 00 10 c9 e1 ff f6 7f 00 00 10 c9 e1 ff f6 7f 00 00 00 00 00 00 00 00 00 00
B 0x15ae7600:
00 00 00 00 00 00 00 00 08 00 00 00 00 00 00 00 08 00 00 00 00 00 00 00 00 c2 e1 ff f6 7f 00 00 00 c2 e1 ff f6 7f 00 00 65 78 74 65 72 6e 61 6c
```

Both tables have identical method pointers at +0x18 and +0x20 within each table. The invoked slot +0x20 is A 0x59cc910 and B 0x59cc200. Bytes at +0x28 are not established as part of the vtable (B reads ASCII "external"). Do not treat them as callable pointers.

### A callback

Bounds: [0x59cc910, 0x59cc960). Relevant original instructions, normalized to RVAs:

```asm
+0x59cc917 mov rcx,[rcx]
+0x59cc91a mov rax,[rcx]
+0x59cc91d mov rsi,[rcx+8]
+0x59cc921 mov qword ptr [rcx],0
+0x59cc928 test rax,rax
+0x59cc92b je +0x59cc958
+0x59cc92d mov rdi,[rax]
+0x59cc930 add rdx,30h
+0x59cc934 mov rbx,rdx
+0x59cc937 call +0x854f080
+0x59cc93c mov [rsp+20h],rax
+0x59cc941 movss xmm2,[module+0x13033f40]
+0x59cc949 mov rcx,rbx
+0x59cc94c mov rdx,rdi
+0x59cc94f mov r9,rsi
+0x59cc952 call +0x6067f70
```

### B callback

Bounds: [0x59cc200, 0x59cc24c).

```asm
+0x59cc207 mov rcx,[rcx]
+0x59cc20a mov rax,[rcx]
+0x59cc20d mov rdi,[rcx+8]
+0x59cc211 mov qword ptr [rcx],0
+0x59cc218 test rax,rax
+0x59cc21b je +0x59cc244
+0x59cc21d mov rsi,rdx
+0x59cc220 mov rbx,[rax]
+0x59cc223 call +0x854f080
+0x59cc228 mov [rsp+20h],rax
+0x59cc22d movss xmm2,[module+0x13017a54]
+0x59cc235 mov rcx,rsi
+0x59cc238 mov rdx,rbx
+0x59cc23b mov r9,rdi
+0x59cc23e call +0x6067f70
```

Both consume a captured reference-like value (clear its first pointer, skip if null), dereference its target-like value, retain its second word in R9, call 0x854f080 and pass that return as the fifth argument. Both invoke the same candidate mutation helper 0x6067f70. A advances the supplied temporary state pointer by 0x30 and supplies f32 18 in XMM2; B passes the base pointer and f32 100. These constants match the getter defaults, and the 0x30 displacement exactly matches the earlier separation of the two keyed volume maps at context+0x810 / +0x840. Strong evidence of a shared map-update operation, but exact argument semantics, actual f32 write and default-removal behavior remain unverified. In particular R9 is a captured word; do not assume its type until the helper dereferences or otherwise consumes it. Do not treat callback as repeatable because it consumes its capture.

### Shared command handoff

Bounds: [0xaf8a65b, 0xaf8a6ee).

```asm
+0xaf8a67d mov [rbp+70h],r8
+0xaf8a681 mov r15,rdx
+0xaf8a684 mov rbx,rcx
...
+0xaf8a68b lea rcx,[module+0x167b6570]
+0xaf8a692 call +0xbecf9f6
+0xaf8a698 mov r14,rdx
+0xaf8a69b mov [rbp+68h],rdx
+0xaf8a69f add r15,0A8h
+0xaf8a6a6 push 58h
+0xaf8a6a8 pop rcx
+0xaf8a6a9 lea r8,[rbp-58h]
+0xaf8a6ad mov rdi,r8
+0xaf8a6b0 mov rsi,[rbp+70h]
+0xaf8a6b4 rep movsb [rdi],[rsi]
+0xaf8a6b6 mov [r8+58h],rax
+0xaf8a6ba lea rcx,[rbp+8]
+0xaf8a6be mov rdx,r15
+0xaf8a6c1 call +0xaf90686
...
+0xaf8a6c7 push 60h
+0xaf8a6c9 pop rcx
+0xaf8a6ca lea rsi,[rbp+8]
+0xaf8a6ce mov rdi,rbx
+0xaf8a6d1 rep movsb [rdi],[rsi]
+0xaf8a6d3 mov [rbx+60h],r14
+0xaf8a6d7 mov byte ptr [rbx+71h],0
```

Copies 88-byte input unchanged, appends an 8-byte helper result, passes the temporary record in R8 with adjusted context in RDX to 0xaf90686. Copies a 96-byte output into outer state and appends the second helper return. This is still a transport/construction boundary, not a confirmed engine receiver. No numeric clamp in the supplied method.

## Fifteenth downstream inspection: native map update record

Developer-supplied DevTools output on build 2383, 2026-12-04.

### Shared mutation helper

Bounds: [0x6067f70, 0x60681c1). The previously inferred R9 argument is now confirmed to be a pointer to the incoming f32. RCX is the map-like state, RDX the key-like word, XMM2 the stock default, and fifth argument an additional captured/helper word (meaning unresolved). Initial register moves preserve those arguments.

```asm
+0x6067fa2 mov rbx,r9
+0x6067fa5 movaps xmm6,xmm2
+0x6067fa8 mov rdi,rdx
+0x6067fab mov rsi,rcx
+0x6067fae mov [rsp+40h],rdx
+0x6067fb3 cmp qword ptr [rcx+18h],0
...
+0x6067fbe lea rcx,[rsi+20h]
+0x6067fc2 lea r14,[rsp+40h]
+0x6067fc7 mov rdx,r14
+0x6067fca call +0xe932538
+0x6067fcf mov rcx,rax
+0x6067fd2 shr rcx,39h
+0x6067fd6 mov r12,[rsi]
+0x6067fd9 mov rdx,[rsi+8]
...
+0x6068011 mov [rsp+28h],rbx
...
+0x6068043 call +0xcfef90
...
+0x60680a8 lea rax,[r12+r14*8]
+0x60680ac movss xmm0,[rax-8]
+0x60680b1 movzx edx,byte ptr [rax-3]
...
+0x60680e7 mov rbx,[rsp+28h]
+0x60680ec movss xmm1,[rbx]
+0x60680f0 ucomiss xmm6,xmm1
+0x60680f3 setp al
+0x60680f6 setne r11b
+0x60680fa or r11b,al
+0x60680fd mov eax,r10d
+0x6068100 or al,dl
+0x6068102 or al,r11b
+0x6068105 test al,1
+0x6068107 je +0x606812d
+0x6068109 ucomiss xmm0,xmm1
+0x606810c setnp al
+0x606810f sete r11b
+0x6068113 and r11b,al
...
+0x606812d lea rcx,[rsp+30h]
+0x6068132 lea r8,[rsp+40h]
+0x6068137 mov rdx,rsi
+0x606813a call +0x688fc90
...
+0x6068152 mov rax,[rsp+110h]
+0x606815a mov [rsp+30h],rax
+0x606815f movss [rsp+38h],xmm1
+0x6068165 mov [rsp+3Ch],r10b
+0x606816a mov [rsp+3Dh],dl
+0x606816e mov [rsp+3Eh],r8w
+0x6068174 lea rcx,[rsp+50h]
+0x6068179 lea r9,[rsp+30h]
+0x606817e mov rdx,rsi
+0x6068181 mov r8,rdi
+0x6068184 call +0x68c41b0
+0x6068189 mov rcx,rsi
+0x606818c call +0x60e9c30
```

This function matches the read-side map layout: control pointer +0, mask +8, count-like field +0x18, hash context +0x20, 24-byte record stride, stored f32 at record+0x10. It reads a matching entry's value and metadata, then reads incoming f32 via R9. It performs default and existing-value equality checks (including unordered comparisons) rather than upper-bound arithmetic. The default/equality paths may skip insertion or remove an entry via 0x688fc90; exact flag semantics are unclassified. Preserve them.

On the update branch it forms a 16-byte record: fifth argument word at +0, unmodified incoming f32 at +8, bytes at +0xc/+0xd and word at +0xe. Passes record pointer in R9, map in RDX, key in R8 and output pointer in RCX to 0x68c41b0. Entry RSP+0x28 corresponds to current RSP+0x110 after eight pushes and allocation 0xa8. This is strong static evidence that the actual insertion/update candidate receives the new float unchanged. The final bucket write has not yet been inspected.

The comparisons with 0x12c (300) and 0x12d (301) are against map+0x18, not a time or a float. They suggest a collection-size maintenance threshold (exact meaning and 0x60e9c30's role not verified); do not conflate with the independent 300-ms telemetry debounce. The entire shown body has no explicit upper-volume clamp. This does not prove that the eventual commit or insertion helper has no cap or that boosted values persist.

### Shared audio transport

Bounds: [0xaf90686, 0xaf906e4).

```asm
+0xaf9069b mov [rbp-10h],r8
+0xaf9069f mov rsi,rdx
+0xaf906a2 mov rbx,rcx
...
+0xaf906a9 mov rcx,rdx
+0xaf906ac call +0x48674e0
+0xaf906b2 test al,al
+0xaf906b4 je +0xaf906cc
+0xaf906b6 mov byte ptr [rbp-1],0
+0xaf906ba mov rcx,rsi
+0xaf906bd mov rdx,[rbp-10h]
+0xaf906c1 call +0xaf90f43
+0xaf906c7 mov byte ptr [rbx],0FFh
...
+0xaf906cc push 60h
+0xaf906ce pop rcx
+0xaf906cf mov rdi,rbx
+0xaf906d2 mov rsi,[rbp-10h]
+0xaf906d6 rep movsb [rdi],[rsi]
```

Checks a context predicate, then either calls 0xaf90f43 with the command record in RDX and writes output tag 0xff, or copies 96 bytes unchanged into the output. This looks like transport readiness/ownership handling, not a proven audio-engine setter. No float arithmetic on this edge. The predicate and called helper semantics are unknown.

## Sixteenth downstream inspection: confirmed native bucket write

Developer-supplied DevTools output on build 2383, 2026-12-04.

### Native map insertion

Bounds: [0x68c41b0, 0x68c43e2). Entry preserves the record pointer in R13 (incoming R9), map pointer in R14 (RDX), key in RSI (R8), output pointer in RDI (RCX). Hash lookup uses 0x8569f20 and key comparison 0xcfef90, both also seen in native getters.

Existing-entry replacement:

```asm
+0x68c430d mov rax,[r14]
+0x68c4310 movups xmm0,[rax+rsi*8-10h]
+0x68c4315 movups [rdi],xmm0
+0x68c4318 movups xmm0,[r13]
+0x68c431d movups [rax+rsi*8-10h],xmm0
+0x68c4322 jmp +0x68c4382
```

New-entry insertion:

```asm
+0x68c4368 neg r9
+0x68c436b lea rcx,[r9+r9*2]
+0x68c436f mov [rax+rcx*8-18h],rsi
+0x68c4374 movups xmm0,[r13]
+0x68c4379 movups [rax+rcx*8-10h],xmm0
+0x68c437e mov byte ptr [rdi+0Dh],2
```

The key occupies the first 8 bytes of a 24-byte bucket. Both paths copy the entire 16-byte supplied value unchanged into the remaining 16 bytes. The f32 at input record+8 therefore lands at bucket+0x10, exactly the offset read by the native getters. No float arithmetic or upper cap in the shown insertion/update paths. This establishes the native map write format statically, including overwrite and insertion, not dynamic acceptance or retention of boosted values. A later commit/merge or sync may still clamp or replace the state. Preserve default removal, metadata, locking and allocation behavior; never directly write buckets.

### Audio transport thunk

The supplied disassembly at 0xaf90f43 has no function bounds. Only the first three instructions belong to this short tail thunk:

```asm
+0xaf90f43 mov rcx,[rcx]
+0xaf90f46 sub rcx,0FFFFFFFFFFFFFF80h
+0xaf90f4a jmp +0xaf943aa
```

Adjusts the dereferenced RCX by +0x80 and tail-jumps, leaving RDX (command record) unchanged. Instructions starting at 0xaf90f4f are adjacent code, not part of this thunk. This does not identify a real receiver; prior consumer may be a send, queue, discard or cleanup path. Defer more transport traversal until numeric validation.

## Next inspection: bounded stock-path dynamic trace

On the still-running v4 build 2383, use temporary observation hooks (no argument changes) at:
- 0x6067f70: incoming float at R9+0, callers 0x59cc957 / 0x59cc243.
- 0x68c41b0: record float at R9+8, caller 0x6068189.
- 0xaf8a65b: command float at R8+4 when byte 0 is 0x27, caller 0x5a39b7f.

Use the actual temporary hook IDs, bounded log limits, and local debug ring; native observation modifies code and has stability risk even without changing values. Filter caller and tag; emit only stage/caller and finite float, not raw argument pointers, target IDs, tokens, or complete frames. Test one consenting target at a time, first a distinct stock-range value then above-stock UI 400, with a quiet source or muted output if measuring numbers only. Restore previous setting and remove only the temporary hooks. Expected (not measured): 400 -> forward 794.3282 -> mutation/insertion <=200 -> command <=200. A repeated above-cap selection may skip insertion because the clamped value is unchanged. Absence of a trace is not proof of no call: log limit, ring eviction, caller filtering and equal-value skips must be considered.

If the stock-path trace corroborates the clamp, design a scoped v5 experiment with explicit disable/rollback and stock sync boundaries. Do not patch shared constants or claim final engine acceptance. No runtime source change or dynamic result in this step.

## Dynamic validation checkpoint

See TEST_RESULTS.md. Control and mutation hooks both recorded six hits; caller 0x59cc243 confirms the predicted B callback edge. Read the already-captured snapshot locally in chronological order: slider RDX preview index 1, offset 8; map mutation R9 preview index 3, offset 0. Extract finite floats only, preserve duplicates, do not export raw pointer previews. Numeric clamp remains pending. Insertion and audio command still lack dynamic observations. The first empty event result is inconclusive; a busy shared ring can evict native events. Prefer immediate retrieval and hit counters before removal. Remove only the two installed temporary hooks (IDs 0/1 after verifying addresses); no restart required.

## Numeric checkpoint and next experiment

User slider 156 -> native mutation 147.2312; slider 400 -> native mutation 200.0000, three repeats each. See TEST_RESULTS.md. Prior forward output 794.3282 at UI 400 is a separate v4 run. Clamp before native update is now dynamically established. Prefer a bounded, separately armed command-path probe before modifying native map writes or unclassified synchronization. Candidate is the common handoff call at observed 0x5a39b7a: R8 is an 88-byte caller-owned stack copy with tag 0x27 and f32 at +4. Validate raw bytes, ABI and route before altering it; pass-through numeric trace first. A one-shot substitution of internal 200 to 400 would test engine acceptance independently of state extension, but command receiver and possible network effects are not proven. It must not be a permanent global booster; use one controlled target and restore the target by explicitly selecting a stock value afterward. No code change or audio measurement in this checkpoint.

## v5 pass-through checkpoint

The shared command handoff is dynamically observed for the user path. At UI 199, operation and command both 198.1527; at 201 operation 200.9093 and command 200; at 400 operation 794.3282 and command 200. All logged command input/output pairs unchanged while probe idle. Duplicate commands observed at 175, 228, 400 and other settings, so a one-shot modification could be immediately superseded. Do not conclude engine rejection from listening alone if a later 200 command follows. Keep the experiment controlled, cancel and explicitly restore stock setting. Final receiver and effective gain remain unverified. See TEST_RESULTS.md for numeric evidence.

## v6 negative listening outcome and resume point

The developer reports no audible increase above 200 after v6. All three observed command handoff inputs were changed to 400, but no actual receiver-side value or output PCM measurement exists. A second clamp, a state reread, command discard or different gain mechanism remain hypotheses; no second clamp has been located. Resume with read-only inspection of 0xaf943aa, the target of 0xaf90f43, and its normal queued/polling path as needed. The predicate in 0xaf90686 can choose a copy-to-output path rather than this thunk; do not assume the thunk is the actual normal receiver or that it sends commands. Prioritize a verified float consumer over further boost experiments. Keep v6 disarmed and restore stock setting. Verify the running binary still matches the recorded build before using RVAs.

## Downstream wrapper and transport predicate

Observed on the same RVA layout, following v6 negative listening outcome:

- 0xaf943aa..0xaf943ec saves RCX in RBX, copies 0x60 (96) bytes from RDX to a stack buffer at RSP+0x20 using REP MOVSB, then calls 0xaf8aac4 at 0xaf943cf (return 0xaf943d4), with RCX original context and RDX stack record. It adjusts the original context by +0x80 and calls 0x8e508ad at 0xaf943db. No float arithmetic, tag dispatch or upper cap in the wrapper. The first call is a candidate transport consumer; the second is unclassified context servicing, possibly release. Neither is proven to be actual audio processing.
- 0x48674e0..0x4867538 obtains a state-like field via dereferenced RCX +0x1c0, calls 0x152e200, reads a word, tests bit 0, and, if clear and not the overflow sentinel -2, attempts atomic compare/exchange from old to old+2, retrying on contention. Returns SETE AL after testing bit 0. This resembles acquisition of a reference/permit on an active object, not gain calculation. Exact semantics unverified.
- Next prioritize bounded disassembly of 0xaf8aac4 and 0x8e508ad and observation of which transport branch actually executes on ordinary volume changes. Do not equate copied command bytes with actual receiver delivery. No new runtime source change.

## Queue producer candidate

- 0xaf8aac4..0xaf8ab38 saves the source RDX and context RCX, calls 0x152e200 on context+8, then performs LOCK XADD [RAX], RBX with RBX initialized to 1. RBX receives the previous counter. Calls 0xaf8aa1c at 0xaf8ab06 with context and old counter. Copies the complete 96-byte record into a stack temporary, then calls 0xaf8af33 at 0xaf8ab26 with RCX returned by the first call, RDX old counter, R8 record pointer. No float arithmetic or upper cap. Shape is consistent with queue position reservation and publication, not proven yet.
- 0x8e508ad..0x8e508d5 calls 0x8e503db, returns if RAX is zero, else loads [RAX+8] into RAX, moves RDX into RCX and tail-jumps via the indirect target at module+0x179ece00 (previously observed dispatch-like slot). Possible notification/waker dispatch, not proven. No gain handling here.
- Prioritize 0xaf8af33 (publication candidate), 0x8e503db (notification candidate), and code references to these queue helpers. Look for corresponding dequeue/read and tag dispatch rather than following every allocator. Verify whether this route is executed by normal volume changes before inferring actual command delivery. No new runtime or audio evidence.

## Queue slot publication and shared wake helper

- 0xaf8af33..0xaf8af90 saves R8 source record, masks ESI (old counter) with 0x1f, passes context and slot index plus metadata at 0x167b65a0 to 0xaf982e6 at 0xaf8af62. Uses returned RAX as copy destination, original source and length 0x60 in call 0x12c842d0 at 0xaf8af73. Then calls 0xaf8b0f9 at 0xaf8af82 with original context and masked index. Consistent with 32-slot block addressing, 96-byte record copy, and publication; exact queue type and receiver unverified. Only observed code reference to this producer helper is 0xaf8ab26. No float arithmetic in this wrapper.
- 0x8e503db leaf starts by reading state at RCX+0x10, atomically ORs bit 1 with CMPXCHG retry. If previous state nonzero, returns zero; otherwise extracts two words from RCX and RCX+8 into RAX/RDX, clears first word and atomically exchanges state to zero. Ret at 0x8e50408; adjacent code starting 0x8e50409 is not part of this leaf. Many code references across the executable. Strongly resembles shared atomic waker extraction/notification machinery, not a volume-specific receiver; defer further traversal. Rust type not proven.
- Next check actual execution of producer route for ordinary unarmed volume changes using bounded observation hooks and immediate hit counters; compare caller-filtered event snapshot if available. Inspect slot address helper 0xaf982e6 and publication helper 0xaf8b0f9, including code references, to locate matching read/dequeue. No proof this branch actually executes on current user-volume traffic; do not assume normal delivery rather than alternate transport path. No new runtime source change.

## Dynamic queue route and candidate readers

Developer installed temporary observation hooks at 0xaf943aa and 0xaf8af33 (IDs 0/1). Both counters initially zero, remained zero at a second observation, then each reached five following the requested volume interaction. This establishes runtime execution of both wrapper and publication functions during the test interval. No caller-filtered numeric record from these hooks was supplied, so individual tag/float correspondence and actual receiver delivery are still unverified. Removal of temporary hooks was not reported.

- 0xaf982e6..0xaf98311 checks index RDX < 0x20, multiplies by 0x60 and returns RCX+index*96; otherwise invokes a bounds-failure path. Three reported direct code references: 0xa053098 (function 0xa053010), 0xa0ada82 (function 0xa0ad9d0), and known producer 0xaf8af62 (function 0xaf8af33). The first two functions are candidate read/access paths; neither is classified yet.
- 0xaf8b0f9..0xaf8b123 constructs 1 << index, obtains address through 0x152e200 on block+0xc10, then LOCK ORs the resulting mask into the word. Only reported reference is 0xaf8af82. Confirms bit publication consistent with the previously inferred 32-slot block (32*96 = 0xc00, plus metadata). No volume math.
- Next remove only the two temporary hooks after verifying IDs, inspect the two other slot-address callers and their references. Look for corresponding readiness-bit test and record copy-out; distinguish normal receive from cleanup/drop. No code change, second clamp or gain evidence.

## Queue reader and likely destruction path

- 0xa053010..0xa05313b: RCX output record, RDX reader state, R8 auxiliary context. Reads block pointer from [RDX] and position from [RDX+0x10], aligns position down to 32 slots and compares block+0xc00. Traverses blocks via 0xaf8b0a7 with DL=2 if necessary. Calls 0xa052ee0, obtains readiness word at block+0xc10 via 0x152e200, tests indexed bit with BT EAX,R14D. If ready, masks slot index with 0x1f and calls known slot helper 0xaf982e6 at 0xa053098. Loads tag byte and remaining 95 bytes from slot; increments reader index for tag <=0xfd; writes tag and copied payload to RCX output (saved in RSI), returns pointer in RAX. If not ready, tests bit 33 and returns sentinel-like tag; missing block returns 0xfe. Confirms static dequeue/copy-out path, no float math in copied payload. Direct callers 0xdd8073b (call 0xdd80770, return 0xdd80775) and 0xdd82dc9 (calls 0xdd82e27, 0xdd82e59). Next inspect these bounded functions for the normal receiver and tag dispatch. Do not interpret invalid/sentinel payload bytes as commands.
- 0xa0ad9d0..0xa0adbb6: similar block traversal, readiness check, slot copy and index increment, reader embedded at context+0x120, position +0x130. For ordinary tag below 0xfe copies 95 payload bytes and calls 0x9fecf60 at 0xa0adaf1 (same helper used for sentinel path at 0xa0adb1f), loops; later traverses blocks from context+0x128 and calls 0x39ca940 with size 0xc20 and alignment 8. This strongly suggests drain/destruction, not normal application of a voice command; exact drop helper semantics not established. References from 0x5f90ea0 and 0xdd7dd99. Deprioritize unless normal reader route disproved.
- No dynamic reader trace, engine-side gain measurement or second clamp yet. The earlier producer counters (five each) are runtime evidence, while this dequeue interpretation is static. No source code change.

## Receive wrappers: drain versus asynchronous poll candidate

- 0xdd8073b..0xdd807a6 reads three words from input context, calls 0xa053010 into a 96-byte stack output at 0xdd80770, tests tag <0xfe, calls context helper 0x707c077 for ordinary records, calls record helper 0xdd7bb82 and loops. Also calls the record helper for the terminal/sentinel record. Shape is consistent with draining/drop, not proven. Reported references 0xdd84628, 0xdd84632 (function 0xdd845c5) and 0xdd84652 (function 0xdd8463f).
- 0xdd82dc9..0xdd82f3b takes RCX output, RDX context and R8 poll-like input. Calls 0x624d23 and tests AL bit 0; may return 0xfe directly. Gets context from [RDX], derives reader at context+0x1a0 and auxiliary context+0x80. Calls 0xa053010 at 0xdd82e27, distinguishes 0xff and 0xfe from ordinary tags. On 0xfe calls 0x8e50409 with context+0x100 and [R8 original], then retries 0xa053010 at 0xdd82e59. Ordinary record branches copy 96 bytes, call context helper 0x707c077 on context+0x1c0, and ultimately copy 96 bytes from [RBP+8] into original output RBX. Returns output pointer in RAX. Other branches return 0xfe/0xff. This is a strong candidate for async receive/poll; no gain math in the shown function. No reported direct code or pointer references from native.refs, which does not establish that the function is unused or prove a virtual call.
- Next dynamically observe entry at 0xa053010 and 0xdd82dc9 during a normal stock-volume change, compare hit counters with idle baseline, and capture only at/caller metadata immediately from the authenticated local event ring. Runtime callers can reveal indirect dispatch. Do not treat queue drain as audio processing. Restore stock volume and keep v6 probe disarmed. Remove temporary hooks after observation. No new code change, engine receipt, gain or second clamp evidence.

## Dynamic receiver checkpoint and independent anchors

Confirmed ordinary tag 0x27 + f32 142.23288 at publication 0xaf8af33; caller 0xaf8ab2b. Receive 0xdd82dc9 dynamically reached from return address 0xe495fee in 0xe495fad..0xe496026. The supplied tail is another async state wrapper (compares output tag to 0xfe, sets state and returns output), not actual application. Next capture caller of this wrapper directly, together with bounded instruction context and static refs of the wrapper/actual caller. Independently inspect exact string reference neighborhoods of SetUserVolume and voice_engine; classify formatting, serialization, initialization versus command processing before pursuing. See TEST_RESULTS.md. No receiver-output value or second clamp proven.

## Outer receive event and OOP-media possibility

0xe496233..0xe49665c calls 0xe495fad at 0xe4964b1 (return 0xe4964b6), checks output tag at RBP+0x18 against 0xfe, and on the non-pending branch at 0xe49655f copies 0x60 bytes to caller output+8, sets a state bit, pushes 0x34 and jumps to 0xe496270. This is consistent with wrapping the original 96-byte queue record in a larger select/event discriminant 0x34; final store and dispatch must be checked in complete function. Other branches produce different outer tags, including 0x2f, 0x31, 0x32, 0x33 and pending-like values. Only reported direct reference to the wrapper is 0xf04c1e1 within 0xf04bce7. Prioritize this full parent function and discriminate outer 0x34 from nested tag 0x27. Separate string-context investigation revealed ops-voice/src/oop_media.rs, voice_engine_create, and oop-media: discord_media. This may indicate an alternative out-of-process media architecture, but feature activation and actual engine process are unknown. Inspect installed binaries and live related processes before investing further in a single-module assumption. No second clamp yet; no new native mutation.

## Dispatcher table navigation

Full bounded static capture of 0xf04bce7..0xf04f826 contains 2861 decoded instructions. Its known receive call at 0xf04c1e1 returns to 0xf04c1e6. Reads outer discriminant from RBP+0x450, nested tag byte from RBP+0x458, copies following 95 bytes to RBP+0x221. At 0xf04c23d subtracts 0x2f from outer tag (negative branch maps to index 1), then dispatches via signed 32-bit table at 0x16eb8f14 (0xf04c248..0xf04c256). For observed outer tag 0x34 candidate index is 5. Candidate nested receive branch at 0xf04c638 checks tag !=0xff, stores R14B at state+0 and 95 payload bytes at state+1; copies 88-byte command and eventually dispatches on byte at state+0x378 via signed rel32 table 0x16eb8f70, 0xf04c7c4..0xf04c7ea. Same inner table also reached from resume branch 0xf04bf0e..0xf04bf23. Candidate nested tag 0x27 index 39. Resolve table entries from exact binary and validate instruction boundaries, then trace direct intra-function control flow and candidate callees. Outer and inner paths must be correlated; neither runtime dispatch of a boosted value nor final gain application is proven. Several explicit CMP 0x27 sites elsewhere compare outer/result tags, so do not equate every numeric comparison with the nested volume command. Sole reported root direct reference 0xf05248e in 0xf052096..0xf055274. Deprioritize generic outer async parent.

## Second clamp — receiver case 0x27

See TEST_RESULTS.md for table entries and exact evidence. At 0x8b15fa8 the RIP-relative MOVSS loads shared 200.0, followed at 0x8b15fb0 by MINSS XMM6,XMM1. Post-clamp consumers 0xaf8d06b (at 0x8b15fd9) and 0x8b2bb90 (at 0x8b16024, sixth/fifth positional arguments differ) remain unclassified. v7 experiment redirects only this instruction's four-byte displacement to aligned immutable non-executable 400.0 bytes in the same module. Validate caller signature, target function and guard/clamp shape, fallback 100 and existing cap 200, unique site and live bytes. This is process-lifetime receiver cap change, not conditional per-target; upstream v6 command probe remains bounded and must be explicitly armed. Disable/cancel restores UI/probe state, not the receiver patch itself; restarting with v6/stock restores original code. No global constant mutation, no native map or sync edits. Signature inferred from supplied disassembly, not yet validated against executable bytes. Build and runtime untested.

## v8 causal control

Zero substitution travels through the scoped queue/dispatch path to the receiver and first post-clamp call, with five matching observed numeric events at each stage. Developer reports audible silence just like normal UI 0. This supports local audible volume control by this command route and rules against a purely cosmetic state-update explanation for this test. It does not show that above-stock values are supported, identify the final gain function, or prove target isolation/persistence. Existing v8 normal-arm test is next; no code change.

## v8 receiver 400 confirmed

Three 400 values observed at scoped call 0x8b15fd9 -> 0xaf8d06b after the receiver clamp; listening result negative. The conditional call at 0x8b16024 -> 0x8b2bb90 has not been dynamically verified. Next examine both functions, not only the first. Prioritize direct float consumers and key-dependent state. Do not equate any newly found min/max instruction with a gain cap without checking operand dataflow. Static bounded capture includes call-site context, candidate scalar constants and refs for the two roots; traversal is heuristic and may omit indirect calls or deep functions.

## Receiver map and task constructor

0xaf8d06b..0xaf8d183 is a hash-table insert/update with 32-byte bucket, f32 at bucket+28. No numeric cap; original returns previous flag and previous f32 in EAX/XMM0, caller 0x8b15fd9 consumes EAX (v8 scoped u32 hook). 0x8b2bb90..0x8b2bbd6 builds 0x3e record, f32 at +0x28, zero if flag nonzero. Its invocation from receiver is gated by 0x8b161fa. Prior dispatcher capture 0xf050ba7 reads 0xb8-byte task records, subtracts 0x3c from tag at 0xf050cd2 and dispatches through table 0x16eb90f4 at 0xf050cec. For 0x3e candidate index 2. Need verify table target, inspect actual task branch, and establish predicate meaning before concluding route or modifying anything. No runtime proof of receiver map write/read, task execution, or third clamp. Alternate constructor caller 0x8b141b6 should be compared.

## Nested task subtype handoff

Outer task 0x3e is a general event container, not unique to volume: alternate constructor emits inner discriminants 0x800000000000000b, 0x13, 0x14, 0x15, 0x11 (high bit set). Volume constructor 0x8b2bb90 emits 0x8000000000000012, key at task+0x10, float task+0x28 (= inner payload+0x20). 0xaf9643d..0xaf965a0 (see task capture exact bounds) takes context and pointer to 96-byte inner record. If context+0x50 nonzero, copies full record, calls 0x8b2b2f4 at 0xaf96484 with RCX=[context+0x50], RDX=[context+0x58], R8=record. Same consumer also called from 0xf05136c when replaying pending 96-byte records. If no active object, nonnegative discriminator branch calls 0xaf853d9; negative record branch buffers up to 256 entries (index <=255, stride 0x60) with allocation helper and overflow handling. No gain arithmetic. Next inspect 0x8b2b2f4 and discriminate actual volume subtype 0x8000000000000012; compare predicate/map lookup helpers. Do not equate any other 0x3e subtype with volume. Dynamic activation of this path still unverified.

## Concrete method slot

Tag 0x8000000000000012 normalizes to 0x12 and dispatch table entry 18 leads to 0x8b2b8a8. Fourth argument XMM3 receives record+0x20, key-like words RDX/R8 from record+0x10/+0x18; indirect method at [second entry argument+0xc0], first entry arg forwarded RCX. Need resolve actual method dynamically because multiple implementations can use this dispatcher. Observe entry to 0x8b2bb90, 0xaf9643d and 0x8b2b2f4 during ordinary volume change. Filter by exact 64-bit subtype using captured peek (not stale record pointers). Resolve table slot only within validated main module extent; table read is after event, not atomic and does not prove immutable lifetime. If outside, stop and inspect module routing. No speculative higher cap or new runtime change.

## Concrete method and scalar conversion

Dynamic subtype capture resolves slot +0xc0 in table 0x16cbcdc0 to method 0xe2c7470. Its first call 0xb51e02b takes volume in XMM0; returned XMM0 is forwarded as fourth argument XMM3 to tail target 0x86b2a10. RCX becomes [original context+0x70]+0x10; RDX and R8 restored from incoming arguments. No clamp in wrapper itself. Inspect both targets and static constants before any v9 mutation. The scalar transform may represent percent-to-gain conversion, clamp, or other mapping; none yet verified. Capture direct float-nearby calls and tail thunks only, not broad async traversal. See TEST_RESULTS.md for dynamic evidence.

## Third clamp: percent-to-linear gain boundary

0xb51e02b..0xb51e060: finite guard, fallback 1.0, clamp [0,200], divide by 100. The previous upstream receiver cap patch cannot affect this function. v9 installs a scoped f32->f32 call hook at the concrete method's validated call site (observed RVA 0xe2c7488), calls original, changes only exact input 400 with original output 2.0 to 4.0 while experiment enabled, and records stock and sent gain. No edits to shared conversion body or other callers, no extra cap patch, no change to native map/sync or upstream probe amplitude. Signature requires complete leaf shape and all three constants, concrete wrapper and setter record construction. Signatures inferred from disassembly; not checked against executable bytes or compiled on Windows yet. Replay of a stored 400 while enabled also qualifies; cancel does not undo native state, manually restore and disable/restart. No identity correlation beyond single-target controlled test.

## v10 downstream control and command trace

Keep v9 scoped conversion, add distinct experimental input token 350 (within receiver cap 400) for arm-half; conversion original returns 2, scoped hook returns 0.5. Existing arm maps 400 to 4, arm-zero unchanged. New read-only numeric trace at setter call 0x86b2acf -> 0x86a6f90 validates stack record construction and consumer copy shape; checks outer tag 0x8000000000000002 and inner 0x0b, reads f32 at +0x28 before handoff, forwards original arguments. Caller discards return. No new gain cap patch. All probes require command hook ready. Tokens can be replayed while test enabled, not per-target; manually restore. Source-only, inferred signature encodings and ABI not Windows tested.

## Engine command investigation after v10

The attenuation result supports actual audible influence beyond the third clamp. Command record 0x8000000000000002 / inner 0x0b, f32 +0x28 confirmed at 0x86b2acf for 0.5. Need verify 4.0 there too. 0x86a6f90 invokes 0xb596370 with copied 0x1a8 bytes at 0x86a7164; its alternate diagnostic paths call 0xb595f30 with command pointer, potentially enum formatting. Focus on these two functions and independent string anchors, not broad global cap search. Their exact roles beyond current observed call contexts remain unverified. If engine-level gain saturates, distinguish range check from audio limiter before changing anything.

## Engine queue and naming tables

0xb596370 normal branch copies full 0x1a8 record and metadata to 0x1b8 bytes, submits via 0xfb7df20 and wakes. 0xb595f30 name dispatch table 0x16847018 uses cleared high-bit index for negative discriminator, 1 otherwise. For outer tag 0x8000000000000002 validate index 2 resolves to 0xb596119 before inner name lookup. At 0xb598a70 nested normalization is inner tag minus 4 for tags >=4, else index 20; pointer table 0x16846718, length table 0x16846610. Candidate inner 0x0b -> index 7. Exact name must be read/validated, not guessed. Next focus 0xfb7df20 and named operation anchors, bounded static capture. No proof of subsequent numeric cap or audio effect from 4.0 in v10.

## SetParticipantGain queue geometry

The validated naming function maps outer tag 0x8000000000000002, inner tag 0x0b to SetParticipantGain. Producer 0xfb7df20 uses 32*0x1b8=0x3700 bytes of slots, followed by sequence +0x3700, next pointer +0x3708, atomic readiness +0x3710, metadata +0x3718. Copy site 0xfb7df89, publish 0xfb7dfac. Search executable code for imul immediate 0x1b8, copy size and geometry displacements; group by function, inspect full bodies for reader candidates and callers. Signature scan cap 64 can truncate; encoding variants and inlining may evade patterns. Exact name reference 0xb597710 may be formatting rather than receiver. No assumption of another cap until dataflow established.

## Targeted receiver candidates

Rare displacement scans (not capped) suggest complementary queue functions near producer 0xfb7df20: 0xfb805c0..0xfb806fb has all three geometry fields, 0xfb95550..0xfb9586c has ready/next, 0xfb7e190..0xfb7e37a base/next, and 0xfb80700, 0xfb98740, 0xfb7b190 next. A prior filter omitted these because broad stride/copy hits were truncated. Read exact roots and bounded callers; verify copy direction and sentinel handling before classifying a dequeue. Exact name-reference parent is not reliable as a handler because actual LEA 0xb597824 points to 0x1683f009, not name 0x1683f068. No new mutation.

## Engine command readers

0xfb95550 returns 0x1b8 command record on success; queue readiness check at 0xfb9567d/0xfb9576c, stride at 0xfb95683/0xfb95776, payload copy and final output at 0xfb957e3. Only direct caller 0xfb972f0 (0xfb9745e). 0xfb80700 nonblocking variant returns record or high-bit sentinel, callers 0xfb95980 at two sites. Distinguish from block recycling, closure and drain paths. Inspect the two actual reader parents and bounded caller ancestry, collecting dispatch tables where detected. No new mutation or confirmed final consumer.

## Actual engine command dispatch candidates

0xfb79490 -> 0xb5c2f40 (site 0xfb7975e). 0xb5c2f40 copies record then invokes 0xb5c4380 with RCX=context, RDX=record, R8 and R9 time-like metadata; both first and subsequent commands go there. Alternate 0xb5accf0 receives 0x1a8 command from shutdown/drain route 0xb5bf030. Inspect both bodies and jump table candidates, specifically trace known outer tag 0x8000000000000002 / inner 0x0b SetParticipantGain and f32 field +0x28. Do not equate transport completion with audio gain application.

## Connection-specific command routing

0xb5accf0 normal processing table 0x168471d8 index 2 -> 0xb5aff6f -> matching connection branch 0xb5b6535 -> call 0xfae7210 at 0xb5b65e6. Nested record begins at original command+8, length 0x120; original gain field +0x28 corresponds to nested +0x20. RDX is selected connection object, R8 nested record, RCX output, R9 engine context. No float arithmetic on this route. State-dependent alternate outer table is a cleanup route. Follow internal discriminator 0x0b in connection dispatcher, not unrelated outer result-table cases. Candidate index 7 (name-table normalization) or 11 (raw tag) are hypotheses only.

## Fourth clamp (SetParticipantGain execution)

0xfae7210 nested tag 0x0b -> index 7 of 0x1705c378 -> 0xfae818c, XMM6=[R8+0x20] at 0xfae81b6. Matching participant lookup jumps from 0xfae825c to 0xfae985c. Clamp [0,2] at 0xfae985f..0xfae986f, old constant 0x13020074=2.0f32, store 0xfae9873 to [RSI-0x1bc], optional associated object lookup and call 0xfc827b0 with scalar in XMM1. v11 redirects only local MOVSS disp32 to immutable 4.0f32; lower clamp, store and other cases unchanged. No global literal modification. The cap remains raised for this experimental process even if disabled; restart stock to restore. No final PCM proof, downstream callee ABI not verified and not hooked. Signature bytes inferred from disassembly, not checked against binary yet.

## After fourth cap

The participant branch stores clamped gain at [rsi-0x1bc]. Calls 0xfc827b0 only if [rsi-0x140] nonzero and lookup at 0xfae988e returns nonnull. XMM1 carries gain; RCX=[returned object]+0x40. v11 trace has no visibility at this call; static patch success is not a dynamic observation. Verify the live MOVSS operand at 0xfae9867 (patched 4.0 expected), inspect 0xfc827b0 and direct callees for ABI and scalar propagation. No inference of fifth clamp from negative listening alone.
