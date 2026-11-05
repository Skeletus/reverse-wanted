
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

0066b0d0 <.text+0x26a0d0>:
  66b0d0:	56                   	push   esi
  66b0d1:	8b f1                	mov    esi,ecx
  66b0d3:	f6 86 da 00 00 00 01 	test   BYTE PTR [esi+0xda],0x1
  66b0da:	c7 86 d4 00 00 00 00 	mov    DWORD PTR [esi+0xd4],0x0
  66b0e1:	00 00 00 
  66b0e4:	74 16                	je     0x66b0fc
  66b0e6:	8d 86 94 00 00 00    	lea    eax,[esi+0x94]
  66b0ec:	50                   	push   eax
  66b0ed:	e8 9e 5e e1 ff       	call   0x480f90
  66b0f2:	83 c4 04             	add    esp,0x4
  66b0f5:	80 a6 da 00 00 00 fe 	and    BYTE PTR [esi+0xda],0xfe
  66b0fc:	5e                   	pop    esi
  66b0fd:	c3                   	ret
  66b0fe:	cc                   	int3
  66b0ff:	cc                   	int3
  66b100:	56                   	push   esi
  66b101:	8b f1                	mov    esi,ecx
  66b103:	8b 06                	mov    eax,DWORD PTR [esi]
  66b105:	ff 50 20             	call   DWORD PTR [eax+0x20]
  66b108:	85 c0                	test   eax,eax
  66b10a:	74 0f                	je     0x66b11b
  66b10c:	8b 16                	mov    edx,DWORD PTR [esi]
  66b10e:	8b ce                	mov    ecx,esi
  66b110:	ff 52 20             	call   DWORD PTR [edx+0x20]
  66b113:	8b 10                	mov    edx,DWORD PTR [eax]
  66b115:	5e                   	pop    esi
  66b116:	8b c8                	mov    ecx,eax
  66b118:	ff 62 64             	jmp    DWORD PTR [edx+0x64]
  66b11b:	8b 8e 9c 00 00 00    	mov    ecx,DWORD PTR [esi+0x9c]
  66b121:	85 c9                	test   ecx,ecx
  66b123:	74 06                	je     0x66b12b
  66b125:	5e                   	pop    esi
  66b126:	e9 c5 ce ff ff       	jmp    0x667ff0
  66b12b:	57                   	push   edi
  66b12c:	8b 7c 24 0c          	mov    edi,DWORD PTR [esp+0xc]
  66b130:	b9 10 00 00 00       	mov    ecx,0x10
  66b135:	be 28 30 8a 00       	mov    esi,0x8a3028
  66b13a:	f3 a5                	rep movs DWORD PTR es:[edi],DWORD PTR ds:[esi]
  66b13c:	5f                   	pop    edi
  66b13d:	5e                   	pop    esi
  66b13e:	c2 04 00             	ret    0x4
  66b141:	cc                   	int3
  66b142:	cc                   	int3
  66b143:	cc                   	int3
  66b144:	cc                   	int3
  66b145:	cc                   	int3
  66b146:	cc                   	int3
  66b147:	cc                   	int3
  66b148:	cc                   	int3
  66b149:	cc                   	int3
  66b14a:	cc                   	int3
  66b14b:	cc                   	int3
  66b14c:	cc                   	int3
  66b14d:	cc                   	int3
  66b14e:	cc                   	int3
  66b14f:	cc                   	int3
  66b150:	56                   	push   esi
  66b151:	8b f1                	mov    esi,ecx
  66b153:	8b 06                	mov    eax,DWORD PTR [esi]
  66b155:	ff 50 20             	call   DWORD PTR [eax+0x20]
  66b158:	85 c0                	test   eax,eax
  66b15a:	74 2d                	je     0x66b189
  66b15c:	8b 16                	mov    edx,DWORD PTR [esi]
  66b15e:	8b ce                	mov    ecx,esi
  66b160:	ff 52 20             	call   DWORD PTR [edx+0x20]
  66b163:	8b 10                	mov    edx,DWORD PTR [eax]
  66b165:	8b c8                	mov    ecx,eax
  66b167:	ff 52 54             	call   DWORD PTR [edx+0x54]
  66b16a:	8b 10                	mov    edx,DWORD PTR [eax]
  66b16c:	8b c8                	mov    ecx,eax
  66b16e:	ff 52 28             	call   DWORD PTR [edx+0x28]
  66b171:	8b 10                	mov    edx,DWORD PTR [eax]
  66b173:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  66b177:	89 11                	mov    DWORD PTR [ecx],edx
  66b179:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  66b17c:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  66b17f:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  66b182:	89 41 08             	mov    DWORD PTR [ecx+0x8],eax
  66b185:	5e                   	pop    esi
  66b186:	c2 04 00             	ret    0x4
  66b189:	8b 15 b4 2f 8a 00    	mov    edx,DWORD PTR ds:0x8a2fb4
  66b18f:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  66b193:	89 11                	mov    DWORD PTR [ecx],edx
  66b195:	a1 b8 2f 8a 00       	mov    eax,ds:0x8a2fb8
  66b19a:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  66b19d:	8b 15 bc 2f 8a 00    	mov    edx,DWORD PTR ds:0x8a2fbc
  66b1a3:	89 51 08             	mov    DWORD PTR [ecx+0x8],edx
  66b1a6:	5e                   	pop    esi
  66b1a7:	c2 04 00             	ret    0x4
  66b1aa:	cc                   	int3
  66b1ab:	cc                   	int3
  66b1ac:	cc                   	int3
  66b1ad:	cc                   	int3
  66b1ae:	cc                   	int3
  66b1af:	cc                   	int3
  66b1b0:	8b 81 d0 00 00 00    	mov    eax,DWORD PTR [ecx+0xd0]
  66b1b6:	85 c0                	test   eax,eax
  66b1b8:	74 09                	je     0x66b1c3
  66b1ba:	8b 00                	mov    eax,DWORD PTR [eax]
  66b1bc:	81 60 10 ff fe ff ff 	and    DWORD PTR [eax+0x10],0xfffffeff
  66b1c3:	c3                   	ret
  66b1c4:	cc                   	int3
  66b1c5:	cc                   	int3
  66b1c6:	cc                   	int3
  66b1c7:	cc                   	int3
  66b1c8:	cc                   	int3
  66b1c9:	cc                   	int3
  66b1ca:	cc                   	int3
  66b1cb:	cc                   	int3
  66b1cc:	cc                   	int3
  66b1cd:	cc                   	int3
  66b1ce:	cc                   	int3
  66b1cf:	cc                   	int3
