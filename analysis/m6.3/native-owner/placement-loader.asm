
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

006829d0 <.text+0x2819d0>:
  6829d0:	8b 44 24 04          	mov    eax,DWORD PTR [esp+0x4]
  6829d4:	81 38 27 40 03 00    	cmp    DWORD PTR [eax],0x34027
  6829da:	0f 85 a2 00 00 00    	jne    0x682a82
  6829e0:	56                   	push   esi
  6829e1:	8d 70 17             	lea    esi,[eax+0x17]
  6829e4:	a1 60 58 92 00       	mov    eax,ds:0x925860
  6829e9:	83 e6 f0             	and    esi,0xfffffff0
  6829ec:	85 c0                	test   eax,eax
  6829ee:	74 0e                	je     0x6829fe
  6829f0:	8b ce                	mov    ecx,esi
  6829f2:	e8 99 01 ff ff       	call   0x672b90
  6829f7:	b8 01 00 00 00       	mov    eax,0x1
  6829fc:	5e                   	pop    esi
  6829fd:	c3                   	ret
  6829fe:	8a 46 0e             	mov    al,BYTE PTR [esi+0xe]
  682a01:	84 c0                	test   al,al
  682a03:	75 1b                	jne    0x682a20
  682a05:	33 c0                	xor    eax,eax
  682a07:	66 39 46 0c          	cmp    WORD PTR [esi+0xc],ax
  682a0b:	c6 46 0e 01          	mov    BYTE PTR [esi+0xe],0x1
  682a0f:	7e 0f                	jle    0x682a20
  682a11:	8d 4e 34             	lea    ecx,[esi+0x34]
  682a14:	0f bf 56 0c          	movsx  edx,WORD PTR [esi+0xc]
  682a18:	40                   	inc    eax
  682a19:	83 c1 40             	add    ecx,0x40
  682a1c:	3b c2                	cmp    eax,edx
  682a1e:	7c f4                	jl     0x682a14
  682a20:	e8 eb 62 06 00       	call   0x6e8d10
  682a25:	84 c0                	test   al,al
  682a27:	74 52                	je     0x682a7b
  682a29:	57                   	push   edi
  682a2a:	33 ff                	xor    edi,edi
  682a2c:	e8 bf 63 06 00       	call   0x6e8df0
  682a31:	83 f8 01             	cmp    eax,0x1
  682a34:	75 02                	jne    0x682a38
  682a36:	8b f8                	mov    edi,eax
  682a38:	a1 00 e0 91 00       	mov    eax,ds:0x91e000
  682a3d:	85 c0                	test   eax,eax
  682a3f:	74 0c                	je     0x682a4d
  682a41:	83 b8 60 19 00 00 01 	cmp    DWORD PTR [eax+0x1960],0x1
  682a48:	75 03                	jne    0x682a4d
  682a4a:	83 cf 04             	or     edi,0x4
  682a4d:	a1 34 2b 98 00       	mov    eax,ds:0x982b34
  682a52:	85 c0                	test   eax,eax
  682a54:	74 16                	je     0x682a6c
  682a56:	81 cf 00 00 08 00    	or     edi,0x80000
  682a5c:	57                   	push   edi
  682a5d:	8b ce                	mov    ecx,esi
  682a5f:	e8 6c fe ff ff       	call   0x6828d0
  682a64:	5f                   	pop    edi
  682a65:	b8 01 00 00 00       	mov    eax,0x1
  682a6a:	5e                   	pop    esi
  682a6b:	c3                   	ret
  682a6c:	81 cf 00 00 04 00    	or     edi,0x40000
  682a72:	57                   	push   edi
  682a73:	8b ce                	mov    ecx,esi
  682a75:	e8 56 fe ff ff       	call   0x6828d0
  682a7a:	5f                   	pop    edi
  682a7b:	b8 01 00 00 00       	mov    eax,0x1
  682a80:	5e                   	pop    esi
  682a81:	c3                   	ret
  682a82:	33 c0                	xor    eax,eax
  682a84:	c3                   	ret
  682a85:	cc                   	int3
  682a86:	cc                   	int3
  682a87:	cc                   	int3
  682a88:	cc                   	int3
  682a89:	cc                   	int3
  682a8a:	cc                   	int3
  682a8b:	cc                   	int3
  682a8c:	cc                   	int3
  682a8d:	cc                   	int3
  682a8e:	cc                   	int3
  682a8f:	cc                   	int3
  682a90:	56                   	push   esi
  682a91:	8b f1                	mov    esi,ecx
  682a93:	e8 b8 2b ff ff       	call   0x675650
  682a98:	89 46 04             	mov    DWORD PTR [esi+0x4],eax
  682a9b:	c7 46 08 00 00 00 00 	mov    DWORD PTR [esi+0x8],0x0
  682aa2:	8b c6                	mov    eax,esi
  682aa4:	5e                   	pop    esi
  682aa5:	c3                   	ret
  682aa6:	cc                   	int3
  682aa7:	cc                   	int3
  682aa8:	cc                   	int3
  682aa9:	cc                   	int3
  682aaa:	cc                   	int3
  682aab:	cc                   	int3
  682aac:	cc                   	int3
  682aad:	cc                   	int3
  682aae:	cc                   	int3
  682aaf:	cc                   	int3
  682ab0:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  682ab6:	6a ff                	push   0xffffffff
  682ab8:	68 c8 b6 87 00       	push   0x87b6c8
  682abd:	50                   	push   eax
  682abe:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  682ac2:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  682ac9:	83 ec 48             	sub    esp,0x48
  682acc:	55                   	push   ebp
  682acd:	8b e9                	mov    ebp,ecx
  682acf:	8a 48 15             	mov    cl,BYTE PTR [eax+0x15]
  682ad2:	84 c9                	test   cl,cl
  682ad4:	56                   	push   esi
  682ad5:	74 4c                	je     0x682b23
  682ad7:	6a 1b                	push   0x1b
  682ad9:	33 f6                	xor    esi,esi
  682adb:	68 20 29 89 00       	push   0x892920
  682ae0:	8d 4c 24 14          	lea    ecx,[esp+0x14]
  682ae4:	c7 44 24 2c 0f 00 00 	mov    DWORD PTR [esp+0x2c],0xf
  682aeb:	00 
  682aec:	89 74 24 28          	mov    DWORD PTR [esp+0x28],esi
  682af0:	c6 44 24 18 00       	mov    BYTE PTR [esp+0x18],0x0
  682af5:	e8 b6 d8 da ff       	call   0x4303b0
  682afa:	8d 44 24 0c          	lea    eax,[esp+0xc]
  682afe:	50                   	push   eax
  682aff:	8d 4c 24 2c          	lea    ecx,[esp+0x2c]
  682b03:	89 74 24 5c          	mov    DWORD PTR [esp+0x5c],esi
  682b07:	e8 44 02 db ff       	call   0x432d50
  682b0c:	68 78 9f 8c 00       	push   0x8c9f78
  682b11:	8d 4c 24 2c          	lea    ecx,[esp+0x2c]
  682b15:	51                   	push   ecx
  682b16:	c7 44 24 30 c0 f2 8b 	mov    DWORD PTR [esp+0x30],0x8bf2c0
  682b1d:	00 
  682b1e:	e8 8d 2b 14 00       	call   0x7c56b0
  682b23:	53                   	push   ebx
  682b24:	8b d8                	mov    ebx,eax
  682b26:	57                   	push   edi
  682b27:	8d 4c 24 6c          	lea    ecx,[esp+0x6c]
  682b2b:	89 5c 24 10          	mov    DWORD PTR [esp+0x10],ebx
  682b2f:	e8 0c ba fe ff       	call   0x66e540
  682b34:	8b 03                	mov    eax,DWORD PTR [ebx]
  682b36:	8a 48 15             	mov    cl,BYTE PTR [eax+0x15]
  682b39:	84 c9                	test   cl,cl
  682b3b:	74 05                	je     0x682b42
  682b3d:	8b 7b 08             	mov    edi,DWORD PTR [ebx+0x8]
  682b40:	eb 19                	jmp    0x682b5b
  682b42:	8b 53 08             	mov    edx,DWORD PTR [ebx+0x8]
  682b45:	8a 4a 15             	mov    cl,BYTE PTR [edx+0x15]
  682b48:	84 c9                	test   cl,cl
  682b4a:	74 04                	je     0x682b50
  682b4c:	8b f8                	mov    edi,eax
  682b4e:	eb 0b                	jmp    0x682b5b
  682b50:	8b 4c 24 6c          	mov    ecx,DWORD PTR [esp+0x6c]
  682b54:	3b cb                	cmp    ecx,ebx
  682b56:	8b 79 08             	mov    edi,DWORD PTR [ecx+0x8]
  682b59:	75 6e                	jne    0x682bc9
  682b5b:	8a 47 15             	mov    al,BYTE PTR [edi+0x15]
  682b5e:	84 c0                	test   al,al
  682b60:	8b 73 04             	mov    esi,DWORD PTR [ebx+0x4]
  682b63:	75 03                	jne    0x682b68
  682b65:	89 77 04             	mov    DWORD PTR [edi+0x4],esi
  682b68:	8b 45 04             	mov    eax,DWORD PTR [ebp+0x4]
  682b6b:	39 58 04             	cmp    DWORD PTR [eax+0x4],ebx
  682b6e:	75 05                	jne    0x682b75
  682b70:	89 78 04             	mov    DWORD PTR [eax+0x4],edi
  682b73:	eb 0b                	jmp    0x682b80
  682b75:	39 1e                	cmp    DWORD PTR [esi],ebx
  682b77:	75 04                	jne    0x682b7d
  682b79:	89 3e                	mov    DWORD PTR [esi],edi
  682b7b:	eb 03                	jmp    0x682b80
  682b7d:	89 7e 08             	mov    DWORD PTR [esi+0x8],edi
