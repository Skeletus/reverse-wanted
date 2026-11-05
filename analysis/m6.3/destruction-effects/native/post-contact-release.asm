
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00698d70 <.text+0x297d70>:
  698d70:	d9 9c 24 88 00 00 00 	fstp   DWORD PTR [esp+0x88]
  698d77:	d9 45 04             	fld    DWORD PTR [ebp+0x4]
  698d7a:	89 8c 24 94 00 00 00 	mov    DWORD PTR [esp+0x94],ecx
  698d81:	d8 66 14             	fsub   DWORD PTR [esi+0x14]
  698d84:	8d 8c 24 88 00 00 00 	lea    ecx,[esp+0x88]
  698d8b:	51                   	push   ecx
  698d8c:	8d 94 24 34 03 00 00 	lea    edx,[esp+0x334]
  698d93:	d9 9c 24 90 00 00 00 	fstp   DWORD PTR [esp+0x90]
  698d9a:	89 84 24 c8 00 00 00 	mov    DWORD PTR [esp+0xc8],eax
  698da1:	d9 45 08             	fld    DWORD PTR [ebp+0x8]
  698da4:	52                   	push   edx
  698da5:	d8 66 18             	fsub   DWORD PTR [esi+0x18]
  698da8:	8b c1                	mov    eax,ecx
  698daa:	50                   	push   eax
  698dab:	d9 9c 24 9c 00 00 00 	fstp   DWORD PTR [esp+0x9c]
  698db2:	e8 b9 88 d6 ff       	call   0x401670
  698db7:	8b 4c 24 70          	mov    ecx,DWORD PTR [esp+0x70]
  698dbb:	83 c4 0c             	add    esp,0xc
  698dbe:	f6 c1 08             	test   cl,0x8
  698dc1:	75 11                	jne    0x698dd4
  698dc3:	8a 53 1c             	mov    dl,BYTE PTR [ebx+0x1c]
  698dc6:	d0 ea                	shr    dl,1
  698dc8:	f6 c2 01             	test   dl,0x1
  698dcb:	74 07                	je     0x698dd4
  698dcd:	b8 01 00 00 00       	mov    eax,0x1
  698dd2:	eb 02                	jmp    0x698dd6
  698dd4:	33 c0                	xor    eax,eax
  698dd6:	c1 e0 04             	shl    eax,0x4
  698dd9:	33 c1                	xor    eax,ecx
  698ddb:	83 e0 10             	and    eax,0x10
  698dde:	33 c8                	xor    ecx,eax
  698de0:	f6 c1 20             	test   cl,0x20
  698de3:	75 10                	jne    0x698df5
  698de5:	8a 46 1c             	mov    al,BYTE PTR [esi+0x1c]
  698de8:	d0 e8                	shr    al,1
  698dea:	a8 01                	test   al,0x1
  698dec:	74 07                	je     0x698df5
  698dee:	b8 01 00 00 00       	mov    eax,0x1
  698df3:	eb 02                	jmp    0x698df7
  698df5:	33 c0                	xor    eax,eax
  698df7:	c1 e0 06             	shl    eax,0x6
  698dfa:	33 c1                	xor    eax,ecx
  698dfc:	83 e0 40             	and    eax,0x40
  698dff:	33 c8                	xor    ecx,eax
  698e01:	68 88 00 00 00       	push   0x88
  698e06:	89 4c 24 68          	mov    DWORD PTR [esp+0x68],ecx
  698e0a:	e8 f1 e5 f8 ff       	call   0x627400
  698e0f:	83 c4 04             	add    esp,0x4
  698e12:	89 44 24 18          	mov    DWORD PTR [esp+0x18],eax
  698e16:	85 c0                	test   eax,eax
  698e18:	c7 84 24 78 03 00 00 	mov    DWORD PTR [esp+0x378],0x0
  698e1f:	00 00 00 00 
  698e23:	74 1d                	je     0x698e42
  698e25:	81 ec 80 00 00 00    	sub    esp,0x80
  698e2b:	8b fc                	mov    edi,esp
  698e2d:	b9 20 00 00 00       	mov    ecx,0x20
  698e32:	8d b4 24 c8 00 00 00 	lea    esi,[esp+0xc8]
  698e39:	f3 a5                	rep movs DWORD PTR es:[edi],DWORD PTR ds:[esi]
  698e3b:	8b c8                	mov    ecx,eax
  698e3d:	e8 8e 83 f8 ff       	call   0x6211d0
  698e42:	8a 5c 24 64          	mov    bl,BYTE PTR [esp+0x64]
  698e46:	f6 c3 10             	test   bl,0x10
  698e49:	c7 84 24 78 03 00 00 	mov    DWORD PTR [esp+0x378],0xffffffff
  698e50:	ff ff ff ff 
  698e54:	74 0c                	je     0x698e62
  698e56:	8b 8c 24 80 03 00 00 	mov    ecx,DWORD PTR [esp+0x380]
  698e5d:	e8 ee e1 ff ff       	call   0x697050
  698e62:	f6 c3 40             	test   bl,0x40
  698e65:	74 0c                	je     0x698e73
  698e67:	8b 8c 24 84 03 00 00 	mov    ecx,DWORD PTR [esp+0x384]
  698e6e:	e8 dd e1 ff ff       	call   0x697050
  698e73:	b0 01                	mov    al,0x1
  698e75:	eb 04                	jmp    0x698e7b
  698e77:	8a 44 24 17          	mov    al,BYTE PTR [esp+0x17]
  698e7b:	8b 8c 24 70 03 00 00 	mov    ecx,DWORD PTR [esp+0x370]
  698e82:	5f                   	pop    edi
  698e83:	5e                   	pop    esi
  698e84:	5d                   	pop    ebp
  698e85:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  698e8c:	5b                   	pop    ebx
  698e8d:	81 c4 6c 03 00 00    	add    esp,0x36c
  698e93:	c3                   	ret
  698e94:	cc                   	int3
  698e95:	cc                   	int3
  698e96:	cc                   	int3
  698e97:	cc                   	int3
  698e98:	cc                   	int3
  698e99:	cc                   	int3
  698e9a:	cc                   	int3
  698e9b:	cc                   	int3
  698e9c:	cc                   	int3
  698e9d:	cc                   	int3
  698e9e:	cc                   	int3
  698e9f:	cc                   	int3
  698ea0:	81 ec 80 02 00 00    	sub    esp,0x280
  698ea6:	53                   	push   ebx
  698ea7:	55                   	push   ebp
  698ea8:	8b e9                	mov    ebp,ecx
  698eaa:	8b 45 78             	mov    eax,DWORD PTR [ebp+0x78]
  698ead:	56                   	push   esi
  698eae:	57                   	push   edi
  698eaf:	8b 38                	mov    edi,DWORD PTR [eax]
  698eb1:	8d 4d 60             	lea    ecx,[ebp+0x60]
  698eb4:	51                   	push   ecx
  698eb5:	8d 4c 24 6c          	lea    ecx,[esp+0x6c]
  698eb9:	e8 a2 e2 de ff       	call   0x487160
  698ebe:	8b 84 24 a0 02 00 00 	mov    eax,DWORD PTR [esp+0x2a0]
  698ec5:	d9 80 98 00 00 00    	fld    DWORD PTR [eax+0x98]
  698ecb:	50                   	push   eax
  698ecc:	dc c0                	fadd   st(0),st
  698ece:	83                   	.byte 0x83
  698ecf:	c0                   	.byte 0xc0
