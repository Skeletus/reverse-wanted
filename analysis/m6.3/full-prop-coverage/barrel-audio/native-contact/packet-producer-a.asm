
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00697e00 <.text+0x296e00>:
  697e00:	d8 43 10             	fadd   DWORD PTR [ebx+0x10]
  697e03:	8b 44 24 38          	mov    eax,DWORD PTR [esp+0x38]
  697e07:	8b 4c 24 3c          	mov    ecx,DWORD PTR [esp+0x3c]
  697e0b:	8b 54 24 54          	mov    edx,DWORD PTR [esp+0x54]
  697e0f:	d9 5c 24 18          	fstp   DWORD PTR [esp+0x18]
  697e13:	c7 84 24 fc 01 00 00 	mov    DWORD PTR [esp+0x1fc],0x0
  697e1a:	00 00 00 00 
  697e1e:	d9 46 ec             	fld    DWORD PTR [esi-0x14]
  697e21:	d8 43 14             	fadd   DWORD PTR [ebx+0x14]
  697e24:	d9 5c 24 1c          	fstp   DWORD PTR [esp+0x1c]
  697e28:	d9 46 f0             	fld    DWORD PTR [esi-0x10]
  697e2b:	d8 43 18             	fadd   DWORD PTR [ebx+0x18]
  697e2e:	89 44 24 30          	mov    DWORD PTR [esp+0x30],eax
  697e32:	89 4c 24 34          	mov    DWORD PTR [esp+0x34],ecx
  697e36:	8b 4e fc             	mov    ecx,DWORD PTR [esi-0x4]
  697e39:	d9 5c 24 20          	fstp   DWORD PTR [esp+0x20]
  697e3d:	8b 46 f8             	mov    eax,DWORD PTR [esi-0x8]
  697e40:	d9 82 e0 00 00 00    	fld    DWORD PTR [edx+0xe0]
  697e46:	8b 16                	mov    edx,DWORD PTR [esi]
  697e48:	d9 44 24 30          	fld    DWORD PTR [esp+0x30]
  697e4c:	89 4c 24 28          	mov    DWORD PTR [esp+0x28],ecx
  697e50:	d8 c9                	fmul   st,st(1)
  697e52:	89 44 24 24          	mov    DWORD PTR [esp+0x24],eax
  697e56:	89 54 24 2c          	mov    DWORD PTR [esp+0x2c],edx
  697e5a:	8b 87 84 00 00 00    	mov    eax,DWORD PTR [edi+0x84]
  697e60:	d9 5c 24 30          	fstp   DWORD PTR [esp+0x30]
  697e64:	d9 44 24 34          	fld    DWORD PTR [esp+0x34]
  697e68:	d8 c9                	fmul   st,st(1)
  697e6a:	d9 5c 24 34          	fstp   DWORD PTR [esp+0x34]
  697e6e:	dd d8                	fstp   st(0)
  697e70:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  697e74:	d8 4b 74             	fmul   DWORD PTR [ebx+0x74]
  697e77:	d9 44 24 2c          	fld    DWORD PTR [esp+0x2c]
  697e7b:	d8 4b 78             	fmul   DWORD PTR [ebx+0x78]
  697e7e:	de c1                	faddp  st(1),st
  697e80:	d9 44 24 24          	fld    DWORD PTR [esp+0x24]
  697e84:	d8 4b 70             	fmul   DWORD PTR [ebx+0x70]
  697e87:	de c1                	faddp  st(1),st
  697e89:	d9 44 24 2c          	fld    DWORD PTR [esp+0x2c]
  697e8d:	d8 8b 88 00 00 00    	fmul   DWORD PTR [ebx+0x88]
  697e93:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  697e97:	d8 8b 84 00 00 00    	fmul   DWORD PTR [ebx+0x84]
  697e9d:	de c1                	faddp  st(1),st
  697e9f:	d9 44 24 24          	fld    DWORD PTR [esp+0x24]
  697ea3:	d8 8b 80 00 00 00    	fmul   DWORD PTR [ebx+0x80]
  697ea9:	de c1                	faddp  st(1),st
  697eab:	d9 44 24 28          	fld    DWORD PTR [esp+0x28]
  697eaf:	d8 8b 94 00 00 00    	fmul   DWORD PTR [ebx+0x94]
  697eb5:	d9 44 24 2c          	fld    DWORD PTR [esp+0x2c]
  697eb9:	d8 8b 98 00 00 00    	fmul   DWORD PTR [ebx+0x98]
  697ebf:	de c1                	faddp  st(1),st
  697ec1:	d9 44 24 24          	fld    DWORD PTR [esp+0x24]
  697ec5:	d8 8b 90 00 00 00    	fmul   DWORD PTR [ebx+0x90]
  697ecb:	de c1                	faddp  st(1),st
  697ecd:	d9 5c 24 48          	fstp   DWORD PTR [esp+0x48]
  697ed1:	d9 c9                	fxch   st(1)
  697ed3:	d8 48 40             	fmul   DWORD PTR [eax+0x40]
  697ed6:	d9 5c 24 40          	fstp   DWORD PTR [esp+0x40]
  697eda:	d8 48 44             	fmul   DWORD PTR [eax+0x44]
  697edd:	d9 44 24 48          	fld    DWORD PTR [esp+0x48]
  697ee1:	d8 48 48             	fmul   DWORD PTR [eax+0x48]
  697ee4:	d9 c0                	fld    st(0)
  697ee6:	d8 c9                	fmul   st,st(1)
  697ee8:	d9 c2                	fld    st(2)
  697eea:	d8 cb                	fmul   st,st(3)
  697eec:	de c1                	faddp  st(1),st
  697eee:	d9 44 24 40          	fld    DWORD PTR [esp+0x40]
  697ef2:	d8 4c 24 40          	fmul   DWORD PTR [esp+0x40]
  697ef6:	de c1                	faddp  st(1),st
  697ef8:	d9 5c 24 14          	fstp   DWORD PTR [esp+0x14]
  697efc:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  697f00:	dd d8                	fstp   st(0)
  697f02:	50                   	push   eax
  697f03:	dd d8                	fstp   st(0)
  697f05:	e8 76 df f2 ff       	call   0x5c5e80
  697f0a:	8b 87 84 00 00 00    	mov    eax,DWORD PTR [edi+0x84]
  697f10:	d9 9c 24 f0 01 00 00 	fstp   DWORD PTR [esp+0x1f0]
  697f17:	8b 88 80 00 00 00    	mov    ecx,DWORD PTR [eax+0x80]
  697f1d:	89 8c 24 a0 01 00 00 	mov    DWORD PTR [esp+0x1a0],ecx
  697f24:	8b 90 84 00 00 00    	mov    edx,DWORD PTR [eax+0x84]
  697f2a:	83 c4 04             	add    esp,0x4
  697f2d:	6a 10                	push   0x10
  697f2f:	8d 4c 24 1c          	lea    ecx,[esp+0x1c]
  697f33:	89 94 24 a4 01 00 00 	mov    DWORD PTR [esp+0x1a4],edx
  697f3a:	8b 80 88 00 00 00    	mov    eax,DWORD PTR [eax+0x88]
  697f40:	51                   	push   ecx
  697f41:	8d 8c 24 e8 00 00 00 	lea    ecx,[esp+0xe8]
  697f48:	89 84 24 ac 01 00 00 	mov    DWORD PTR [esp+0x1ac],eax
  697f4f:	e8 dc 08 df ff       	call   0x488830
  697f54:	84 c0                	test   al,al
  697f56:	75 37                	jne    0x697f8f
  697f58:	8d 4c 24 4c          	lea    ecx,[esp+0x4c]
  697f5c:	c7 84 24 fc 01 00 00 	mov    DWORD PTR [esp+0x1fc],0xffffffff
  697f63:	ff ff ff ff 
  697f67:	e8 c4 24 dc ff       	call   0x45a430
  697f6c:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  697f70:	8b 8c 24 08 02 00 00 	mov    ecx,DWORD PTR [esp+0x208]
  697f77:	40                   	inc    eax
  697f78:	83 c5 30             	add    ebp,0x30
  697f7b:	83 c6 30             	add    esi,0x30
  697f7e:	3b c1                	cmp    eax,ecx
  697f80:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  697f84:	0f 8c 56 fe ff ff    	jl     0x697de0
  697f8a:	e9 3f 02 00 00       	jmp    0x6981ce
  697f8f:	8d 4c 24 60          	lea    ecx,[esp+0x60]
  697f93:	e8 38 23 ff ff       	call   0x68a2d0
  697f98:	d9 84 24 d0 01 00 00 	fld    DWORD PTR [esp+0x1d0]
  697f9f:	d8 8c 24 d0 01 00 00 	fmul   DWORD PTR [esp+0x1d0]
  697fa6:	d9 84 24 d4 01 00 00 	fld    DWORD PTR [esp+0x1d4]
  697fad:	d8 8c 24 d4 01 00 00 	fmul   DWORD PTR [esp+0x1d4]
  697fb4:	de c1                	faddp  st(1),st
  697fb6:	d9 84 24 d8 01 00 00 	fld    DWORD PTR [esp+0x1d8]
  697fbd:	d8 8c 24 d8 01 00 00 	fmul   DWORD PTR [esp+0x1d8]
  697fc4:	de c1                	faddp  st(1),st
  697fc6:	d9 5c 24 14          	fstp   DWORD PTR [esp+0x14]
  697fca:	8b 54 24 14          	mov    edx,DWORD PTR [esp+0x14]
  697fce:	52                   	push   edx
  697fcf:	e8 ac de f2 ff       	call   0x5c5e80
  697fd4:	d9 5c 24 14          	fstp   DWORD PTR [esp+0x14]
  697fd8:	8b 4c 24 2c          	mov    ecx,DWORD PTR [esp+0x2c]
  697fdc:	8b 44 24 28          	mov    eax,DWORD PTR [esp+0x28]
  697fe0:	8b 54 24 30          	mov    edx,DWORD PTR [esp+0x30]
  697fe4:	89 4c 24 78          	mov    DWORD PTR [esp+0x78],ecx
  697fe8:	8b 4c 24 20          	mov    ecx,DWORD PTR [esp+0x20]
  697fec:	89 44 24 74          	mov    DWORD PTR [esp+0x74],eax
  697ff0:	8b 44 24 1c          	mov    eax,DWORD PTR [esp+0x1c]
  697ff4:	89 4c 24 68          	mov    DWORD PTR [esp+0x68],ecx
  697ff8:	89 54 24 7c          	mov    DWORD PTR [esp+0x7c],edx
  697ffc:	8b 54 24 24          	mov    edx,DWORD PTR [esp+0x24]
  698000:	8d 4f 48             	lea    ecx,[edi+0x48]
  698003:	89 44 24 64          	mov    DWORD PTR [esp+0x64],eax
  698007:	8b 01                	mov    eax,DWORD PTR [ecx]
  698009:	83 c4 04             	add    esp,0x4
  69800c:	89 54 24 68          	mov    DWORD PTR [esp+0x68],edx
  698010:	ff 50 04             	call   DWORD PTR [eax+0x4]
  698013:	d9 84 24 b0 01 00 00 	fld    DWORD PTR [esp+0x1b0]
  69801a:	8b 48 08             	mov    ecx,DWORD PTR [eax+0x8]
  69801d:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  698023:	83 c0 08             	add    eax,0x8
  698026:	8d 73 20             	lea    esi,[ebx+0x20]
  698029:	89 8c 24 9c 00 00 00 	mov    DWORD PTR [esp+0x9c],ecx
  698030:	8b d6                	mov    edx,esi
  698032:	8b 02                	mov    eax,DWORD PTR [edx]
  698034:	8b 4a 04             	mov    ecx,DWORD PTR [edx+0x4]
  698037:	8b 52 08             	mov    edx,DWORD PTR [edx+0x8]
  69803a:	89 84 24 b0 00 00 00 	mov    DWORD PTR [esp+0xb0],eax
  698041:	8b 45 0c             	mov    eax,DWORD PTR [ebp+0xc]
  698044:	89 44 24 6c          	mov    DWORD PTR [esp+0x6c],eax
  698048:	8b 44 24 7c          	mov    eax,DWORD PTR [esp+0x7c]
  69804c:	83 e0 fb             	and    eax,0xfffffffb
  69804f:	89 8c 24 b4 00 00 00 	mov    DWORD PTR [esp+0xb4],ecx
  698056:	8b 4c 24 50          	mov    ecx,DWORD PTR [esp+0x50]
  69805a:	89 94 24 b8 00 00 00 	mov    DWORD PTR [esp+0xb8],edx
  698061:	83 c8 03             	or     eax,0x3
  698064:	33 d2                	xor    edx,edx
  698066:	89 8c 24 dc 00 00 00 	mov    DWORD PTR [esp+0xdc],ecx
  69806d:	83 bc 24 e8 01 00 00 	cmp    DWORD PTR [esp+0x1e8],0x2
  698074:	02 
  698075:	8b 8c 24 c8 01 00 00 	mov    ecx,DWORD PTR [esp+0x1c8]
  69807c:	0f 94 c2             	sete   dl
  69807f:	89 8c 24 d4 00 00 00 	mov    DWORD PTR [esp+0xd4],ecx
  698086:	8b 8c 24 bc 01 00 00 	mov    ecx,DWORD PTR [esp+0x1bc]
  69808d:	89 74 24 14          	mov    DWORD PTR [esp+0x14],esi
  698091:	89 8c 24 84 00 00 00 	mov    DWORD PTR [esp+0x84],ecx
  698098:	c1 e2 07             	shl    edx,0x7
  69809b:	33 d0                	xor    edx,eax
  69809d:	81 e2 80 00 00 00    	and    edx,0x80
  6980a3:	33 c2                	xor    eax,edx
  6980a5:	8b 94 24 cc 01 00 00 	mov    edx,DWORD PTR [esp+0x1cc]
  6980ac:	89 44 24 7c          	mov    DWORD PTR [esp+0x7c],eax
  6980b0:	8b 84 24 c4 01 00 00 	mov    eax,DWORD PTR [esp+0x1c4]
  6980b7:	89 84 24 d0 00 00 00 	mov    DWORD PTR [esp+0xd0],eax
  6980be:	8b 84 24 b8 01 00 00 	mov    eax,DWORD PTR [esp+0x1b8]
  6980c5:	89 84 24 80 00 00 00 	mov    DWORD PTR [esp+0x80],eax
  6980cc:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  6980d0:	89 84 24 8c 00 00 00 	mov    DWORD PTR [esp+0x8c],eax
  6980d7:	df e0                	fnstsw ax
  6980d9:	89 94 24 d8 00 00 00 	mov    DWORD PTR [esp+0xd8],edx
  6980e0:	f6 c4 41             	test   ah,0x41
  6980e3:	8b 94 24 c0 01 00 00 	mov    edx,DWORD PTR [esp+0x1c0]
  6980ea:	89 94 24 88 00 00 00 	mov    DWORD PTR [esp+0x88],edx
  6980f1:	75 0f                	jne    0x698102
  6980f3:	d9 05 6c 09 89 00    	fld    DWORD PTR ds:0x89096c
  6980f9:	d8 b4 24 b0 01 00 00 	fdiv   DWORD PTR [esp+0x1b0]
  698100:	eb 06                	jmp    0x698108
  698102:	d9 05 68 09 89 00    	fld    DWORD PTR ds:0x890968
  698108:	d8 4c 24 10          	fmul   DWORD PTR [esp+0x10]
  69810c:	83 c5 20             	add    ebp,0x20
  69810f:	8b 4d 00             	mov    ecx,DWORD PTR [ebp+0x0]
  698112:	8b 55 04             	mov    edx,DWORD PTR [ebp+0x4]
  698115:	8b 45 08             	mov    eax,DWORD PTR [ebp+0x8]
  698118:	d9 9c 24 bc 00 00 00 	fstp   DWORD PTR [esp+0xbc]
  69811f:	68 88 00 00 00       	push   0x88
  698124:	c7 84 24 d0 00 00 00 	mov    DWORD PTR [esp+0xd0],0x0
  69812b:	00 00 00 00 
  69812f:	89 8c 24 94 00 00 00 	mov    DWORD PTR [esp+0x94],ecx
  698136:	89 94 24 98 00 00 00 	mov    DWORD PTR [esp+0x98],edx
  69813d:	89 84 24 9c 00 00 00 	mov    DWORD PTR [esp+0x9c],eax
  698144:	e8 b7 f2 f8 ff       	call   0x627400
  698149:	83 c4 04             	add    esp,0x4
  69814c:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  698150:	85 c0                	test   eax,eax
  698152:	c6 84 24 fc 01 00 00 	mov    BYTE PTR [esp+0x1fc],0x1
  698159:	01 
  69815a:	74 21                	je     0x69817d
  69815c:	81 ec 80 00 00 00    	sub    esp,0x80
  698162:	8b fc                	mov    edi,esp
  698164:	b9 20 00 00 00       	mov    ecx,0x20
  698169:	8d b4 24 e0 00 00 00 	lea    esi,[esp+0xe0]
  698170:	f3 a5                	rep movs DWORD PTR es:[edi],DWORD PTR ds:[esi]
  698172:	8b c8                	mov    ecx,eax
  698174:	e8 57 90 f8 ff       	call   0x6211d0
  698179:	8b 74 24 14          	mov    esi,DWORD PTR [esp+0x14]
  69817d:	8b 8c 24 84 01 00 00 	mov    ecx,DWORD PTR [esp+0x184]
  698184:	8b 94 24 88 01 00 00 	mov    edx,DWORD PTR [esp+0x188]
  69818b:	8b 84 24 8c 01 00 00 	mov    eax,DWORD PTR [esp+0x18c]
  698192:	83 c3 30             	add    ebx,0x30
  698195:	89 0b                	mov    DWORD PTR [ebx],ecx
  698197:	8b 8c 24 78 01 00 00 	mov    ecx,DWORD PTR [esp+0x178]
  69819e:	89 53 04             	mov    DWORD PTR [ebx+0x4],edx
  6981a1:	8b 94 24 7c 01 00 00 	mov    edx,DWORD PTR [esp+0x17c]
  6981a8:	89 0e                	mov    DWORD PTR [esi],ecx
  6981aa:	89 43 08             	mov    DWORD PTR [ebx+0x8],eax
  6981ad:	8b 84 24 80 01 00 00 	mov    eax,DWORD PTR [esp+0x180]
  6981b4:	89 56 04             	mov    DWORD PTR [esi+0x4],edx
  6981b7:	8d 4c 24 4c          	lea    ecx,[esp+0x4c]
  6981bb:	89 46 08             	mov    DWORD PTR [esi+0x8],eax
  6981be:	c7 84 24 fc 01 00 00 	mov    DWORD PTR [esp+0x1fc],0xffffffff
  6981c5:	ff ff ff ff 
  6981c9:	e8 62 22 dc ff       	call   0x45a430
  6981ce:	8b 8c 24 f4 01 00 00 	mov    ecx,DWORD PTR [esp+0x1f4]
  6981d5:	5f                   	pop    edi
  6981d6:	5e                   	pop    esi
  6981d7:	5d                   	pop    ebp
  6981d8:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  6981df:	5b                   	pop    ebx
  6981e0:	81 c4 f0 01 00 00    	add    esp,0x1f0
  6981e6:	c2 08 00             	ret    0x8
  6981e9:	cc                   	int3
  6981ea:	cc                   	int3
  6981eb:	cc                   	int3
  6981ec:	cc                   	int3
  6981ed:	cc                   	int3
  6981ee:	cc                   	int3
  6981ef:	cc                   	int3
  6981f0:	8a 44 24 04          	mov    al,BYTE PTR [esp+0x4]
  6981f4:	84 c0                	test   al,al
  6981f6:	74 0c                	je     0x698204
  6981f8:	8b 41 28             	mov    eax,DWORD PTR [ecx+0x28]
  6981fb:	8b 00                	mov    eax,DWORD PTR [eax]
  6981fd:	80                   	.byte 0x80
  6981fe:	48                   	dec    eax
  6981ff:	1d                   	.byte 0x1d
