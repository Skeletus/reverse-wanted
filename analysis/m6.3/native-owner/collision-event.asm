
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

0063b300 <.text+0x23a300>:
  63b300:	00 00                	add    BYTE PTR [eax],al
  63b302:	00 c7                	add    bh,al
  63b304:	06                   	push   es
  63b305:	f8                   	clc
  63b306:	66 8a 00             	data16 mov al,BYTE PTR [eax]
  63b309:	5f                   	pop    edi
  63b30a:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  63b311:	5e                   	pop    esi
  63b312:	81 c4 98 00 00 00    	add    esp,0x98
  63b318:	c3                   	ret
  63b319:	cc                   	int3
  63b31a:	cc                   	int3
  63b31b:	cc                   	int3
  63b31c:	cc                   	int3
  63b31d:	cc                   	int3
  63b31e:	cc                   	int3
  63b31f:	cc                   	int3
  63b320:	6a ff                	push   0xffffffff
  63b322:	68 d6 94 87 00       	push   0x8794d6
  63b327:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  63b32d:	50                   	push   eax
  63b32e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  63b335:	81 ec 44 01 00 00    	sub    esp,0x144
  63b33b:	53                   	push   ebx
  63b33c:	55                   	push   ebp
  63b33d:	8b e9                	mov    ebp,ecx
  63b33f:	56                   	push   esi
  63b340:	57                   	push   edi
  63b341:	89 6c 24 34          	mov    DWORD PTR [esp+0x34],ebp
  63b345:	c7 45 00 c0 75 8a 00 	mov    DWORD PTR [ebp+0x0],0x8a75c0
  63b34c:	8b 45 34             	mov    eax,DWORD PTR [ebp+0x34]
  63b34f:	33 ff                	xor    edi,edi
  63b351:	3b c7                	cmp    eax,edi
  63b353:	89 bc 24 5c 01 00 00 	mov    DWORD PTR [esp+0x15c],edi
  63b35a:	0f 84 d1 02 00 00    	je     0x63b631
  63b360:	8b 0d 1c 05 93 00    	mov    ecx,DWORD PTR ds:0x93051c
  63b366:	50                   	push   eax
  63b367:	a1 14 05 93 00       	mov    eax,ds:0x930514
  63b36c:	8d 14 c8             	lea    edx,[eax+ecx*8]
  63b36f:	52                   	push   edx
  63b370:	50                   	push   eax
  63b371:	e8 7a 9e f9 ff       	call   0x5d51f0
  63b376:	83 c4 0c             	add    esp,0xc
  63b379:	3b c7                	cmp    eax,edi
  63b37b:	0f 84 b0 02 00 00    	je     0x63b631
  63b381:	8b 58 04             	mov    ebx,DWORD PTR [eax+0x4]
  63b384:	3b df                	cmp    ebx,edi
  63b386:	0f 84 a5 02 00 00    	je     0x63b631
  63b38c:	39 7d 28             	cmp    DWORD PTR [ebp+0x28],edi
  63b38f:	89 7c 24 14          	mov    DWORD PTR [esp+0x14],edi
  63b393:	75 13                	jne    0x63b3a8
  63b395:	8b 03                	mov    eax,DWORD PTR [ebx]
  63b397:	8d 4d 08             	lea    ecx,[ebp+0x8]
  63b39a:	51                   	push   ecx
  63b39b:	8b cb                	mov    ecx,ebx
  63b39d:	ff 50 70             	call   DWORD PTR [eax+0x70]
  63b3a0:	84 c0                	test   al,al
  63b3a2:	0f 84 89 02 00 00    	je     0x63b631
  63b3a8:	39 7d 18             	cmp    DWORD PTR [ebp+0x18],edi
  63b3ab:	75 1b                	jne    0x63b3c8
  63b3ad:	8b 55 08             	mov    edx,DWORD PTR [ebp+0x8]
  63b3b0:	51                   	push   ecx
  63b3b1:	8b c4                	mov    eax,esp
  63b3b3:	89 10                	mov    DWORD PTR [eax],edx
  63b3b5:	8b 03                	mov    eax,DWORD PTR [ebx]
  63b3b7:	8b cb                	mov    ecx,ebx
  63b3b9:	89 64 24 14          	mov    DWORD PTR [esp+0x14],esp
  63b3bd:	ff 50 4c             	call   DWORD PTR [eax+0x4c]
  63b3c0:	3b c7                	cmp    eax,edi
  63b3c2:	0f 85 69 02 00 00    	jne    0x63b631
  63b3c8:	51                   	push   ecx
  63b3c9:	8b 4d 10             	mov    ecx,DWORD PTR [ebp+0x10]
  63b3cc:	8b c4                	mov    eax,esp
  63b3ce:	89 08                	mov    DWORD PTR [eax],ecx
  63b3d0:	8b 55 0c             	mov    edx,DWORD PTR [ebp+0xc]
  63b3d3:	89 64 24 14          	mov    DWORD PTR [esp+0x14],esp
  63b3d7:	51                   	push   ecx
  63b3d8:	8b c4                	mov    eax,esp
  63b3da:	89 64 24 18          	mov    DWORD PTR [esp+0x18],esp
  63b3de:	51                   	push   ecx
  63b3df:	89 10                	mov    DWORD PTR [eax],edx
  63b3e1:	8b 4d 08             	mov    ecx,DWORD PTR [ebp+0x8]
  63b3e4:	8b c4                	mov    eax,esp
  63b3e6:	89 08                	mov    DWORD PTR [eax],ecx
  63b3e8:	8b 13                	mov    edx,DWORD PTR [ebx]
  63b3ea:	8b cb                	mov    ecx,ebx
  63b3ec:	89 64 24 1c          	mov    DWORD PTR [esp+0x1c],esp
  63b3f0:	ff 52 5c             	call   DWORD PTR [edx+0x5c]
  63b3f3:	8b f0                	mov    esi,eax
  63b3f5:	3b f7                	cmp    esi,edi
  63b3f7:	0f 84 34 02 00 00    	je     0x63b631
  63b3fd:	8b 06                	mov    eax,DWORD PTR [esi]
  63b3ff:	8b ce                	mov    ecx,esi
  63b401:	ff 50 40             	call   DWORD PTR [eax+0x40]
  63b404:	8b f8                	mov    edi,eax
  63b406:	85 ff                	test   edi,edi
  63b408:	0f 84 a2 00 00 00    	je     0x63b4b0
  63b40e:	8b 03                	mov    eax,DWORD PTR [ebx]
  63b410:	8d 8c 24 14 01 00 00 	lea    ecx,[esp+0x114]
  63b417:	51                   	push   ecx
  63b418:	8b cb                	mov    ecx,ebx
  63b41a:	ff 50 3c             	call   DWORD PTR [eax+0x3c]
  63b41d:	8d 94 24 d4 00 00 00 	lea    edx,[esp+0xd4]
  63b424:	52                   	push   edx
  63b425:	8b cf                	mov    ecx,edi
  63b427:	e8 64 57 fe ff       	call   0x620b90
  63b42c:	8d 84 24 94 00 00 00 	lea    eax,[esp+0x94]
  63b433:	50                   	push   eax
  63b434:	8d 8c 24 18 01 00 00 	lea    ecx,[esp+0x118]
  63b43b:	51                   	push   ecx
  63b43c:	8d 94 24 dc 00 00 00 	lea    edx,[esp+0xdc]
  63b443:	52                   	push   edx
  63b444:	e8 b7 f6 f8 ff       	call   0x5cab00
  63b449:	8b 45 2c             	mov    eax,DWORD PTR [ebp+0x2c]
  63b44c:	83 c4 0c             	add    esp,0xc
  63b44f:	85 c0                	test   eax,eax
  63b451:	75 69                	jne    0x63b4bc
  63b453:	8b 7d 30             	mov    edi,DWORD PTR [ebp+0x30]
  63b456:	85 ff                	test   edi,edi
  63b458:	0f 95 c0             	setne  al
  63b45b:	88 44 24 14          	mov    BYTE PTR [esp+0x14],al
  63b45f:	8b 4c 24 14          	mov    ecx,DWORD PTR [esp+0x14]
  63b463:	51                   	push   ecx
  63b464:	56                   	push   esi
  63b465:	6a 00                	push   0x0
  63b467:	8d 94 24 a0 00 00 00 	lea    edx,[esp+0xa0]
  63b46e:	52                   	push   edx
  63b46f:	8d                   	.byte 0x8d
