
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

006a6da0 <.text+0x2a5da0>:
  6a6da0:	8a 54 24 1c          	mov    dl,BYTE PTR [esp+0x1c]
  6a6da4:	53                   	push   ebx
  6a6da5:	32 db                	xor    bl,bl
  6a6da7:	33 c0                	xor    eax,eax
  6a6da9:	f6 c2 01             	test   dl,0x1
  6a6dac:	74 05                	je     0x6a6db3
  6a6dae:	b8 08 00 00 00       	mov    eax,0x8
  6a6db3:	f6 c2 0e             	test   dl,0xe
  6a6db6:	74 70                	je     0x6a6e28
  6a6db8:	f6 c2 08             	test   dl,0x8
  6a6dbb:	74 03                	je     0x6a6dc0
  6a6dbd:	83 c8 04             	or     eax,0x4
  6a6dc0:	f6 c2 02             	test   dl,0x2
  6a6dc3:	74 03                	je     0x6a6dc8
  6a6dc5:	83 c8 01             	or     eax,0x1
  6a6dc8:	f6 c2 04             	test   dl,0x4
  6a6dcb:	74 03                	je     0x6a6dd0
  6a6dcd:	83 c8 02             	or     eax,0x2
  6a6dd0:	f6 c2 40             	test   dl,0x40
  6a6dd3:	74 2c                	je     0x6a6e01
  6a6dd5:	8d 54 24 08          	lea    edx,[esp+0x8]
  6a6dd9:	52                   	push   edx
  6a6dda:	8b 54 24 1c          	mov    edx,DWORD PTR [esp+0x1c]
  6a6dde:	50                   	push   eax
  6a6ddf:	8b 44 24 24          	mov    eax,DWORD PTR [esp+0x24]
  6a6de3:	50                   	push   eax
  6a6de4:	8b 44 24 20          	mov    eax,DWORD PTR [esp+0x20]
  6a6de8:	52                   	push   edx
  6a6de9:	8b 54 24 1c          	mov    edx,DWORD PTR [esp+0x1c]
  6a6ded:	50                   	push   eax
  6a6dee:	52                   	push   edx
  6a6def:	83 c1 98             	add    ecx,0xffffff98
  6a6df2:	e8 a9 30 ff ff       	call   0x699ea0
  6a6df7:	84 c0                	test   al,al
  6a6df9:	74 2d                	je     0x6a6e28
  6a6dfb:	b0 01                	mov    al,0x1
  6a6dfd:	5b                   	pop    ebx
  6a6dfe:	c2 1c 00             	ret    0x1c
  6a6e01:	84 d2                	test   dl,dl
  6a6e03:	79 23                	jns    0x6a6e28
  6a6e05:	8d 54 24 08          	lea    edx,[esp+0x8]
  6a6e09:	52                   	push   edx
  6a6e0a:	8b 54 24 18          	mov    edx,DWORD PTR [esp+0x18]
  6a6e0e:	50                   	push   eax
  6a6e0f:	8b 44 24 20          	mov    eax,DWORD PTR [esp+0x20]
  6a6e13:	50                   	push   eax
  6a6e14:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  6a6e18:	52                   	push   edx
  6a6e19:	50                   	push   eax
  6a6e1a:	83 c1 98             	add    ecx,0xffffff98
  6a6e1d:	e8 2e 30 ff ff       	call   0x699e50
  6a6e22:	84 c0                	test   al,al
  6a6e24:	b0 01                	mov    al,0x1
  6a6e26:	75 02                	jne    0x6a6e2a
  6a6e28:	8a c3                	mov    al,bl
  6a6e2a:	5b                   	pop    ebx
  6a6e2b:	c2 1c 00             	ret    0x1c
  6a6e2e:	cc                   	int3
  6a6e2f:	cc                   	int3
