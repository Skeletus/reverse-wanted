
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

00697020 <.text+0x296020>:
  697020:	8a 44 24 04          	mov    al,BYTE PTR [esp+0x4]
  697024:	8b 54 24 08          	mov    edx,DWORD PTR [esp+0x8]
  697028:	84 c0                	test   al,al
  69702a:	8b 41 28             	mov    eax,DWORD PTR [ecx+0x28]
  69702d:	8b 00                	mov    eax,DWORD PTR [eax]
  69702f:	74 0d                	je     0x69703e
  697031:	80 48 1c 02          	or     BYTE PTR [eax+0x1c],0x2
  697035:	89 91 bc 00 00 00    	mov    DWORD PTR [ecx+0xbc],edx
  69703b:	c2 08 00             	ret    0x8
  69703e:	80 60 1c fd          	and    BYTE PTR [eax+0x1c],0xfd
  697042:	89 91 bc 00 00 00    	mov    DWORD PTR [ecx+0xbc],edx
  697048:	c2 08 00             	ret    0x8
  69704b:	cc                   	int3
  69704c:	cc                   	int3
  69704d:	cc                   	int3
  69704e:	cc                   	int3
  69704f:	cc                   	int3
  697050:	8b 41 78             	mov    eax,DWORD PTR [ecx+0x78]
  697053:	8b 00                	mov    eax,DWORD PTR [eax]
  697055:	8a 50 1c             	mov    dl,BYTE PTR [eax+0x1c]
  697058:	d0 ea                	shr    dl,1
  69705a:	f6 c2 01             	test   dl,0x1
  69705d:	74 37                	je     0x697096
  69705f:	80 60 1c fd          	and    BYTE PTR [eax+0x1c],0xfd
  697063:	8b 41 48             	mov    eax,DWORD PTR [ecx+0x48]
  697066:	83 c1 48             	add    ecx,0x48
  697069:	56                   	push   esi
  69706a:	ff 50 04             	call   DWORD PTR [eax+0x4]
  69706d:	8b 10                	mov    edx,DWORD PTR [eax]
  69706f:	8b c8                	mov    ecx,eax
  697071:	ff 52 74             	call   DWORD PTR [edx+0x74]
  697074:	8b f0                	mov    esi,eax
  697076:	85 f6                	test   esi,esi
  697078:	74 1b                	je     0x697095
  69707a:	57                   	push   edi
  69707b:	8b 3e                	mov    edi,DWORD PTR [esi]
  69707d:	6a 02                	push   0x2
  69707f:	6a 00                	push   0x0
  697081:	e8 5a 1d 05 00       	call   0x6e8de0
  697086:	51                   	push   ecx
  697087:	d9 1c 24             	fstp   DWORD PTR [esp]
  69708a:	68 d9 90 1b c9       	push   0xc91b90d9
  69708f:	8b ce                	mov    ecx,esi
  697091:	ff 57 34             	call   DWORD PTR [edi+0x34]
  697094:	5f                   	pop    edi
  697095:	5e                   	pop    esi
  697096:	c3                   	ret
  697097:	cc                   	int3
  697098:	cc                   	int3
  697099:	cc                   	int3
  69709a:	cc                   	int3
  69709b:	cc                   	int3
  69709c:	cc                   	int3
  69709d:	cc                   	int3
  69709e:	cc                   	int3
  69709f:	cc                   	int3
  6970a0:	8b 41 28             	mov    eax,DWORD PTR [ecx+0x28]
  6970a3:	8b 00                	mov    eax,DWORD PTR [eax]
  6970a5:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  6970a9:	8b 11                	mov    edx,DWORD PTR [ecx]
  6970ab:	83 c0 40             	add    eax,0x40
  6970ae:	89 10                	mov    DWORD PTR [eax],edx
  6970b0:	8b 51 04             	mov    edx,DWORD PTR [ecx+0x4]
  6970b3:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  6970b6:	8b 49 08             	mov    ecx,DWORD PTR [ecx+0x8]
  6970b9:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  6970bc:	c2 04 00             	ret    0x4
  6970bf:	cc                   	int3
  6970c0:	8b 41 30             	mov    eax,DWORD PTR [ecx+0x30]
  6970c3:	d9 44 24 04          	fld    DWORD PTR [esp+0x4]
  6970c7:	8b 08                	mov    ecx,DWORD PTR [eax]
  6970c9:	d9 41 2c             	fld    DWORD PTR [ecx+0x2c]
  6970cc:	da e9                	fucompp
  6970ce:	df e0                	fnstsw ax
  6970d0:	f6 c4 44             	test   ah,0x44
  6970d3:	7b 42                	jnp    0x697117
  6970d5:	d9 44 24 04          	fld    DWORD PTR [esp+0x4]
  6970d9:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  6970df:	df e0                	fnstsw ax
  6970e1:	f6 c4 41             	test   ah,0x41
  6970e4:	75 31                	jne    0x697117
  6970e6:	d9 44 24 04          	fld    DWORD PTR [esp+0x4]
  6970ea:	8b 54 24 04          	mov    edx,DWORD PTR [esp+0x4]
  6970ee:	d8 71 2c             	fdiv   DWORD PTR [ecx+0x2c]
  6970f1:	89 51 2c             	mov    DWORD PTR [ecx+0x2c],edx
  6970f4:	d9 05 6c 09 89 00    	fld    DWORD PTR ds:0x89096c
  6970fa:	d8 74 24 04          	fdiv   DWORD PTR [esp+0x4]
  6970fe:	d9                   	.byte 0xd9
  6970ff:	59                   	pop    ecx
