
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00677a70 <.text+0x276a70>:
  677a70:	81 c1 1c ff ff ff    	add    ecx,0xffffff1c
  677a76:	e9 75 fe ff ff       	jmp    0x6778f0
  677a7b:	cc                   	int3
  677a7c:	cc                   	int3
  677a7d:	cc                   	int3
  677a7e:	cc                   	int3
  677a7f:	cc                   	int3
  677a80:	51                   	push   ecx
  677a81:	53                   	push   ebx
  677a82:	8b d8                	mov    ebx,eax
  677a84:	f6 47 10 01          	test   BYTE PTR [edi+0x10],0x1
  677a88:	0f 84 8e 00 00 00    	je     0x677b1c
  677a8e:	a1 a8 87 8f 00       	mov    eax,ds:0x8f87a8
  677a93:	85 c0                	test   eax,eax
  677a95:	56                   	push   esi
  677a96:	be a0 87 8f 00       	mov    esi,0x8f87a0
  677a9b:	0f 84 7a 00 00 00    	je     0x677b1b
  677aa1:	39 1e                	cmp    DWORD PTR [esi],ebx
  677aa3:	74 0e                	je     0x677ab3
  677aa5:	8b 46 24             	mov    eax,DWORD PTR [esi+0x24]
  677aa8:	83 c6 1c             	add    esi,0x1c
  677aab:	85 c0                	test   eax,eax
  677aad:	75 f2                	jne    0x677aa1
  677aaf:	5e                   	pop    esi
  677ab0:	5b                   	pop    ebx
  677ab1:	59                   	pop    ecx
  677ab2:	c3                   	ret
  677ab3:	8b 46 08             	mov    eax,DWORD PTR [esi+0x8]
  677ab6:	50                   	push   eax
  677ab7:	8b cf                	mov    ecx,edi
  677ab9:	e8 22 1c de ff       	call   0x4596e0
  677abe:	8b 4e 10             	mov    ecx,DWORD PTR [esi+0x10]
  677ac1:	51                   	push   ecx
  677ac2:	8b cf                	mov    ecx,edi
  677ac4:	e8 17 1c de ff       	call   0x4596e0
  677ac9:	8b cb                	mov    ecx,ebx
  677acb:	be 01 00 00 00       	mov    esi,0x1
  677ad0:	6a 00                	push   0x0
  677ad2:	d3 e6                	shl    esi,cl
  677ad4:	68 e8 36 c1 cd       	push   0xcdc136e8
  677ad9:	8b cf                	mov    ecx,edi
  677adb:	e8 30 cd dd ff       	call   0x454810
  677ae0:	85 c0                	test   eax,eax
  677ae2:	75 0a                	jne    0x677aee
  677ae4:	6a 04                	push   0x4
  677ae6:	e8 c5 ee fa ff       	call   0x6269b0
  677aeb:	83 c4 04             	add    esp,0x4
  677aee:	8b 18                	mov    ebx,DWORD PTR [eax]
  677af0:	85 de                	test   esi,ebx
  677af2:	74 27                	je     0x677b1b
  677af4:	68 e8 36 c1 cd       	push   0xcdc136e8
  677af9:	8b cf                	mov    ecx,edi
  677afb:	e8 e0 1b de ff       	call   0x4596e0
  677b00:	6a 01                	push   0x1
  677b02:	8d 54 24 0c          	lea    edx,[esp+0xc]
  677b06:	f7 d6                	not    esi
  677b08:	52                   	push   edx
  677b09:	23 de                	and    ebx,esi
  677b0b:	68 e8 36 c1 cd       	push   0xcdc136e8
  677b10:	8b cf                	mov    ecx,edi
  677b12:	89 5c 24 14          	mov    DWORD PTR [esp+0x14],ebx
  677b16:	e8 c5 e5 ff ff       	call   0x6760e0
  677b1b:	5e                   	pop    esi
  677b1c:	5b                   	pop    ebx
  677b1d:	59                   	pop    ecx
  677b1e:	c3                   	ret
  677b1f:	cc                   	int3
  677b20:	6a ff                	push   0xffffffff
  677b22:	68 f0 aa 87 00       	push   0x87aaf0
  677b27:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  677b2d:	50                   	push   eax
  677b2e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  677b35:	83 ec 40             	sub    esp,0x40
  677b38:	8b 44 24 50          	mov    eax,DWORD PTR [esp+0x50]
  677b3c:	55                   	push   ebp
  677b3d:	56                   	push   esi
  677b3e:	33 f6                	xor    esi,esi
  677b40:	56                   	push   esi
  677b41:	56                   	push   esi
  677b42:	8b e9                	mov    ebp,ecx
  677b44:	50                   	push   eax
  677b45:	89 6c 24 14          	mov    DWORD PTR [esp+0x14],ebp
  677b49:	e8 62 f1 dd ff       	call   0x456cb0
  677b4e:	8d 4c 24 28          	lea    ecx,[esp+0x28]
  677b52:	89 74 24 50          	mov    DWORD PTR [esp+0x50],esi
  677b56:	e8 d5 af dd ff       	call   0x452b30
  677b5b:	8b 54 24 60          	mov    edx,DWORD PTR [esp+0x60]
  677b5f:	8d 4c 24 28          	lea    ecx,[esp+0x28]
  677b63:	51                   	push   ecx
  677b64:	8b 4c 24 60          	mov    ecx,DWORD PTR [esp+0x60]
  677b68:	52                   	push   edx
  677b69:	c6 44 24 58 01       	mov    BYTE PTR [esp+0x58],0x1
  677b6e:	e8 ed cb dd ff       	call   0x454760
  677b73:	84 c0                	test   al,al
  677b75:	0f 84 3c 01 00 00    	je     0x677cb7
  677b7b:	57                   	push   edi
  677b7c:	56                   	push   esi
  677b7d:	56                   	push   esi
  677b7e:	68 54 9a 8a 00       	push   0x8a9a54
  677b83:	8b cd                	mov    ecx,ebp
  677b85:	e8 b6 f1 dd ff       	call   0x456d40
  677b8a:	50                   	push   eax
  677b8b:	8b cd                	mov    ecx,ebp
  677b8d:	e8 ce 42 de ff       	call   0x45be60
  677b92:	8d 4c 24 2c          	lea    ecx,[esp+0x2c]
  677b96:	e8 a5 b1 dd ff       	call   0x452d40
  677b9b:	8b f8                	mov    edi,eax
  677b9d:	3b fe                	cmp    edi,esi
  677b9f:	89 7c 24 64          	mov    DWORD PTR [esp+0x64],edi
  677ba3:	89 74 24 5c          	mov    DWORD PTR [esp+0x5c],esi
  677ba7:	0f 86 09 01 00 00    	jbe    0x677cb6
  677bad:	53                   	push   ebx
  677bae:	8b ff                	mov    edi,edi
  677bb0:	8b 44 24 3c          	mov    eax,DWORD PTR [esp+0x3c]
  677bb4:	85 c0                	test   eax,eax
  677bb6:	74 0a                	je     0x677bc2
  677bb8:	85 f6                	test   esi,esi
  677bba:	0f 85 e8 00 00 00    	jne    0x677ca8
  677bc0:	eb 0a                	jmp    0x677bcc
  677bc2:	56                   	push   esi
  677bc3:	8d 4c 24 34          	lea    ecx,[esp+0x34]
  677bc7:	e8 64 d0 dd ff       	call   0x454c30
  677bcc:	85 c0                	test   eax,eax
  677bce:	0f 84 d4 00 00 00    	je     0x677ca8
  677bd4:	8b 08                	mov    ecx,DWORD PTR [eax]
  677bd6:	8b 70 04             	mov    esi,DWORD PTR [eax+0x4]
  677bd9:	8b 58 08             	mov    ebx,DWORD PTR [eax+0x8]
  677bdc:	56                   	push   esi
  677bdd:	8d 54 24 44          	lea    edx,[esp+0x44]
  677be1:	89 4c 24 18          	mov    DWORD PTR [esp+0x18],ecx
  677be5:	52                   	push   edx
  677be6:	8b cd                	mov    ecx,ebp
  677be8:	e8 d3 ca dd ff       	call   0x4546c0
  677bed:	8d 4c 24 40          	lea    ecx,[esp+0x40]
  677bf1:	c6 44 24 58 02       	mov    BYTE PTR [esp+0x58],0x2
  677bf6:	e8 45 b1 dd ff       	call   0x452d40
  677bfb:	8b f8                	mov    edi,eax
  677bfd:	85 ff                	test   edi,edi
  677bff:	0f 86 8d 00 00 00    	jbe    0x677c92
  677c05:	57                   	push   edi
  677c06:	56                   	push   esi
  677c07:	8b cd                	mov    ecx,ebp
  677c09:	e8 32 14 de ff       	call   0x459040
  677c0e:	56                   	push   esi
  677c0f:	8d 44 24 24          	lea    eax,[esp+0x24]
  677c13:	50                   	push   eax
  677c14:	8b cd                	mov    ecx,ebp
  677c16:	e8 a5 ca dd ff       	call   0x4546c0
  677c1b:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  677c1f:	c6 44 24 58 03       	mov    BYTE PTR [esp+0x58],0x3
  677c24:	e8 37 0a de ff       	call   0x458660
  677c29:	33 f6                	xor    esi,esi
  677c2b:	85 ff                	test   edi,edi
  677c2d:	8b e8                	mov    ebp,eax
  677c2f:	76 4f                	jbe    0x677c80
  677c31:	81 fd 5e ec 16 3c    	cmp    ebp,0x3c16ec5e
  677c37:	74 33                	je     0x677c6c
  677c39:	81 fd 81 63 b3 4c    	cmp    ebp,0x4cb36381
  677c3f:	74                   	.byte 0x74
