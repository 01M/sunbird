# Selected original binary evidence

Selected excerpts from the user-reported DevTools output on 2026-12-04. This is not a full disassembly archive. Addresses apply only to the investigated build; see [BUILD_FINGERPRINT.md](BUILD_FINGERPRINT.md) for the current executable fingerprint. No proprietary executable, user IDs, live pointer dumps or private audio are included.

## Forward conversion site and wrapper

```text
+0xdb33d86
66 0f 6f c6 e8 78 fe fa f6 90 66 0f 6f f0 48 8b 4f 20 48 8b 57 28 80 7f 40 01 75 29 4c 8b 47 38
+0x4ae3c07
48 83 ec 28 f3 0f 5a c0 e8 ac 38 3f 07 f2 0f 5a c0 48 83 c4 28 c3 56 57 48 83 ec 48 48 89 ce 48
```

Corrected forward pattern matched exactly one site: +0xdb33d86. The CALL is +4 bytes, NOP +9, second MOVDQA +10. The next 9 bytes load callback context fields. The wrapper converts f32 to f64, calls math, converts result back to f32.

## Stream constructor call site and helper

```text
+0x6da9d41
48 89 42 10 0f 10 01 0f 29 02 48 89 f9 e8 57 79 50 fc 90 48 8b 4d 00 48 89 4e 78 0f 10 45 d0 0f
+0x32b16aa
55 56 57 48 81 ec 90 00 00 00 48 8d ac 24 80 00 00 00 48 c7 45 08 fe ff ff ff 48 89 55 f8 48 89 cf c6 45 07 01 48 8d 0d 0a c5 33 10 e8 55 2e ca 02 90 48 89 d6 48 89 55 f0 48 8d 55 a8 48 89 02 48 8b 45 f8 0f 10 00 0f 11 42 08 48 8b 40 10 48 89 42 18 c6 42 41 00 48 89 f9 e8 24 4a 00 00 90 48 89 c1 e8 17 c6 34 fd 90 48 89 f0 48 81 c4 90 00 00 00 5f 5e 5d c3
```

Selected stream anchor scan result (three raw matches):

```text
+0x6da9d20
+0xc807d26
+0xc808c8f
```

The call site is anchor+46. Callee copies the 24-byte argument into a structure at +8 (16-byte copy to +8, final 8-byte copy to +0x18). The float at argument +0x10 becomes +0x18. Downstream call +0x32b1704 -> +0x32b612d -> +0xdc8018e (last edge is a thunk, earlier static analysis).

## User caller and constructor

```text
+0x6d98da0
c6 85 77 05 00 00 00 48 8d 8d d8 04 00 00 48 89 c2 4d 89 f9 e8 63 ee 00 00 90 48 8d bd 50 04 00 00 48 8d b5 d8 04 00 00 b9 88 00 00 00 f3 a4 c6 85 76 05 00 00 01 48 8d 8d e8 03 00 00 4c 89 f2
+0x6da7c1c
55 56 57 48 81 ec a0 00 00 00 48 8d ac 24 80 00 00 00 48 c7 45 18 fe ff ff ff 4c 89 45 08 48 89 d7 48 89 ce c6 45 17 01 4c 89 4c 24 20 4c 8d 05 9f 5b 84 0c 48 8d 4d d0 6a 4f 41 59 e8 d1 f6 dc fd 90 48 8b 4d 08 48 8b 41 10 48 8d 55 b0 48 89 42 10 0f 10 01 0f 29 02 48 89 f9 e8 bf 63 50 fc 90 48 8b 4d 00 48 89 4e 78 0f 10 45 d0 0f 10 4d e0 0f 10 55 f0 0f 11 56 68 0f 11 4e 58 0f 11 46 48 48 89 06 c6 86 80 00 00 00 00 48 89 f0 48 81
```

Selected disassembly (RVA targets normalized from the supplied machine bytes):

```asm
+0x6d98da0 mov byte ptr [rbp+577h],0
+0x6d98da7 lea rcx,[rbp+4D8h]
+0x6d98dae mov rdx,rax
+0x6d98db1 mov r9,r15
+0x6d98db4 call +0x6da7c1c
+0x6d98db9 nop
+0x6d98dba lea rdi,[rbp+450h]
+0x6d98dc1 lea rsi,[rbp+4D8h]
+0x6d98dc8 mov ecx,88h
+0x6d98dcd rep movsb [rdi],[rsi]

+0x6da7c36 mov [rbp+8],r8
+0x6da7c3a mov rdi,rdx
+0x6da7c3d mov rsi,rcx
+0x6da7c5e mov rcx,[rbp+8]
+0x6da7c62 mov rax,[rcx+10h]
+0x6da7c66 lea rdx,[rbp-50h]
+0x6da7c6a mov [rdx+10h],rax
+0x6da7c6e movups xmm0,[rcx]
+0x6da7c71 movaps [rdx],xmm0
+0x6da7c74 mov rcx,rdi
+0x6da7c77 call +0x32ae03b
+0x6da7c7c nop
```

The user hook at the caller's CALL logs the input f32 at R8+0x10; the native constructor copies it unchanged. The constructor's next callee was subsequently disassembled; see [TRANSPORT.md](TRANSPORT.md). It is not a proven engine setter.

## Dynamic hook counts

User reported no active stream during the test; different users' voice sliders were changed. Cumulative counts:

| Hook target | Initial | First interaction | Second interaction |
| --- | ---: | ---: | ---: |
| 0x31ca716 | 0 | 0 | 0 |
| 0x6d98d25 | 0 | 27 | 57 |
| 0x6d9d253 | 0 | 0 | 0 |

All hooks installed with log limit 1 (total hits continue increasing). These counts prove the active construction branch, not operation completion. The subsequent v4 journal contains actual numeric user and stream operation values: [TRACE_V4.md](TRACE_V4.md).
