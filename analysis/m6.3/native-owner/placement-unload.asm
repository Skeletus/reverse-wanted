
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

0067c040 <.text+0x27b040>:
  67c040:	56                   	push   esi
  67c041:	8b 74 24 08          	mov    esi,DWORD PTR [esp+0x8]
  67c045:	81 3e 27 40 03 00    	cmp    DWORD PTR [esi],0x34027
  67c04b:	75 24                	jne    0x67c071
  67c04d:	a1 60 58 92 00       	mov    eax,ds:0x925860
  67c052:	85 c0                	test   eax,eax
  67c054:	75 14                	jne    0x67c06a
  67c056:	e8 b5 cc 06 00       	call   0x6e8d10
  67c05b:	84 c0                	test   al,al
  67c05d:	74 0b                	je     0x67c06a
  67c05f:	8d 4e 17             	lea    ecx,[esi+0x17]
  67c062:	83 e1 f0             	and    ecx,0xfffffff0
  67c065:	e8 16 ff ff ff       	call   0x67bf80
  67c06a:	b8 01 00 00 00       	mov    eax,0x1
  67c06f:	5e                   	pop    esi
  67c070:	c3                   	ret
  67c071:	33 c0                	xor    eax,eax
  67c073:	5e                   	pop    esi
  67c074:	c3                   	ret
  67c075:	cc                   	int3
  67c076:	cc                   	int3
  67c077:	cc                   	int3
  67c078:	cc                   	int3
  67c079:	cc                   	int3
  67c07a:	cc                   	int3
  67c07b:	cc                   	int3
  67c07c:	cc                   	int3
  67c07d:	cc                   	int3
  67c07e:	cc                   	int3
  67c07f:	cc                   	int3
  67c080:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  67c086:	6a ff                	push   0xffffffff
  67c088:	68 10 ae 87 00       	push   0x87ae10
  67c08d:	50                   	push   eax
  67c08e:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  67c092:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  67c099:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  67c09c:	83 ec 24             	sub    esp,0x24
  67c09f:	53                   	push   ebx
  67c0a0:	33 db                	xor    ebx,ebx
  67c0a2:	3b cb                	cmp    ecx,ebx
  67c0a4:	75 12                	jne    0x67c0b8
  67c0a6:	32 c0                	xor    al,al
  67c0a8:	5b                   	pop    ebx
  67c0a9:	8b 4c 24 24          	mov    ecx,DWORD PTR [esp+0x24]
  67c0ad:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  67c0b4:	83 c4 30             	add    esp,0x30
  67c0b7:	c3                   	ret
  67c0b8:	57                   	push   edi
  67c0b9:	8b 7c 24 3c          	mov    edi,DWORD PTR [esp+0x3c]
  67c0bd:	39 5f 04             	cmp    DWORD PTR [edi+0x4],ebx
  67c0c0:	75 13                	jne    0x67c0d5
  67c0c2:	5f                   	pop    edi
  67c0c3:	32 c0                	xor    al,al
  67c0c5:	5b                   	pop    ebx
  67c0c6:	8b 4c 24 24          	mov    ecx,DWORD PTR [esp+0x24]
  67c0ca:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  67c0d1:	83 c4 30             	add    esp,0x30
  67c0d4:	c3                   	ret
  67c0d5:	57                   	push   edi
  67c0d6:	8d 4c 24 1c          	lea    ecx,[esp+0x1c]
  67c0da:	e8 51 7b d8 ff       	call   0x403c30
  67c0df:	f6 44 24 28 01       	test   BYTE PTR [esp+0x28],0x1
  67c0e4:	89 5c 24 34          	mov    DWORD PTR [esp+0x34],ebx
  67c0e8:	74 09                	je     0x67c0f3
  67c0ea:	8d 4c 24 18          	lea    ecx,[esp+0x18]
  67c0ee:	e8 dd e4 dd ff       	call   0x45a5d0
  67c0f3:	55                   	push   ebp
  67c0f4:	56                   	push   esi
  67c0f5:	33 ed                	xor    ebp,ebp
  67c0f7:	eb 07                	jmp    0x67c100
  67c0f9:	8b 7c 24 44          	mov    edi,DWORD PTR [esp+0x44]
  67c0fd:	8d 49 00             	lea    ecx,[ecx+0x0]
  67c100:	39 1d a8 87 8f 00    	cmp    DWORD PTR ds:0x8f87a8,ebx
  67c106:	be a0 87 8f 00       	mov    esi,0x8f87a0
  67c10b:	0f 84 92 00 00 00    	je     0x67c1a3
  67c111:	39 2e                	cmp    DWORD PTR [esi],ebp
  67c113:	74 0f                	je     0x67c124
  67c115:	8b 46 24             	mov    eax,DWORD PTR [esi+0x24]
  67c118:	83 c6 1c             	add    esi,0x1c
  67c11b:	3b c3                	cmp    eax,ebx
  67c11d:	75 f2                	jne    0x67c111
  67c11f:	e9 7f 00 00 00       	jmp    0x67c1a3
  67c124:	55                   	push   ebp
  67c125:	57                   	push   edi
  67c126:	e8 55 6d ff ff       	call   0x672e80
  67c12b:	8b f8                	mov    edi,eax
  67c12d:	83 c4 08             	add    esp,0x8
  67c130:	3b fb                	cmp    edi,ebx
  67c132:	7e 6f                	jle    0x67c1a3
  67c134:	8d 4c 24 10          	lea    ecx,[esp+0x10]
  67c138:	e8 f3 69 dd ff       	call   0x452b30
  67c13d:	8b 56 18             	mov    edx,DWORD PTR [esi+0x18]
  67c140:	8d 4c 24 10          	lea    ecx,[esp+0x10]
  67c144:	51                   	push   ecx
  67c145:	8b 4c 24 4c          	mov    ecx,DWORD PTR [esp+0x4c]
  67c149:	52                   	push   edx
  67c14a:	c6 44 24 44 01       	mov    BYTE PTR [esp+0x44],0x1
  67c14f:	e8                   	.byte 0xe8
