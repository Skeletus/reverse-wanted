
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

006722c0 <.text+0x2712c0>:
  6722c0:	6a ff                	push   0xffffffff
  6722c2:	68 02 a9 87 00       	push   0x87a902
  6722c7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  6722cd:	50                   	push   eax
  6722ce:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  6722d5:	83 ec 30             	sub    esp,0x30
  6722d8:	8b 44 24 4c          	mov    eax,DWORD PTR [esp+0x4c]
  6722dc:	85 c0                	test   eax,eax
  6722de:	53                   	push   ebx
  6722df:	55                   	push   ebp
  6722e0:	56                   	push   esi
  6722e1:	8b f1                	mov    esi,ecx
  6722e3:	57                   	push   edi
  6722e4:	89 74 24 10          	mov    DWORD PTR [esp+0x10],esi
  6722e8:	74 05                	je     0x6722ef
  6722ea:	8d 48 34             	lea    ecx,[eax+0x34]
  6722ed:	eb 02                	jmp    0x6722f1
  6722ef:	33 c9                	xor    ecx,ecx
  6722f1:	8b 54 24 58          	mov    edx,DWORD PTR [esp+0x58]
  6722f5:	6a 06                	push   0x6
  6722f7:	51                   	push   ecx
  6722f8:	8b c4                	mov    eax,esp
  6722fa:	89 10                	mov    DWORD PTR [eax],edx
  6722fc:	8b 44 24 5c          	mov    eax,DWORD PTR [esp+0x5c]
  672300:	89 64 24 64          	mov    DWORD PTR [esp+0x64],esp
  672304:	50                   	push   eax
  672305:	51                   	push   ecx
  672306:	8b ce                	mov    ecx,esi
  672308:	e8 e3 a2 08 00       	call   0x6fc5f0
  67230d:	85 f6                	test   esi,esi
  67230f:	c7 44 24 48 00 00 00 	mov    DWORD PTR [esp+0x48],0x0
  672316:	00 
  672317:	74 05                	je     0x67231e
  672319:	8d 4e 10             	lea    ecx,[esi+0x10]
  67231c:	eb 02                	jmp    0x672320
  67231e:	33 c9                	xor    ecx,ecx
  672320:	8d be 94 00 00 00    	lea    edi,[esi+0x94]
  672326:	57                   	push   edi
  672327:	68 d0 39 40 00       	push   0x4039d0
  67232c:	c7 07 70 09 89 00    	mov    DWORD PTR [edi],0x890970
  672332:	89 4f 04             	mov    DWORD PTR [edi+0x4],ecx
  672335:	e8 f6 55 f6 ff       	call   0x5d7930
  67233a:	c7 07 f4 93 8a 00    	mov    DWORD PTR [edi],0x8a93f4
  672340:	85 f6                	test   esi,esi
  672342:	c6 44 24 48 01       	mov    BYTE PTR [esp+0x48],0x1
  672347:	74 05                	je     0x67234e
  672349:	8d 4e 10             	lea    ecx,[esi+0x10]
  67234c:	eb 02                	jmp    0x672350
  67234e:	33 c9                	xor    ecx,ecx
  672350:	8d be 9c 00 00 00    	lea    edi,[esi+0x9c]
  672356:	57                   	push   edi
  672357:	68 30 7d 66 00       	push   0x667d30
  67235c:	c7 07 70 09 89 00    	mov    DWORD PTR [edi],0x890970
  672362:	89 4f 04             	mov    DWORD PTR [edi+0x4],ecx
  672365:	e8 c6 55 f6 ff       	call   0x5d7930
  67236a:	c7 07 b8 93 8a 00    	mov    DWORD PTR [edi],0x8a93b8
  672370:	8b 5c 24 60          	mov    ebx,DWORD PTR [esp+0x60]
  672374:	6a 00                	push   0x0
  672376:	6a 00                	push   0x0
  672378:	8d 8e a4 00 00 00    	lea    ecx,[esi+0xa4]
  67237e:	53                   	push   ebx
  67237f:	c6 44 24 54 02       	mov    BYTE PTR [esp+0x54],0x2
  672384:	e8 17 75 ff ff       	call   0x6698a0
  672389:	c7 07 18 9a 8a 00    	mov    DWORD PTR [edi],0x8a9a18
  67238f:	c7 06 f4 99 8a 00    	mov    DWORD PTR [esi],0x8a99f4
  672395:	c7 46 08 ec 99 8a 00 	mov    DWORD PTR [esi+0x8],0x8a99ec
  67239c:	c7 46 2c d0 99 8a 00 	mov    DWORD PTR [esi+0x2c],0x8a99d0
  6723a3:	c7 46 34 50 99 8a 00 	mov    DWORD PTR [esi+0x34],0x8a9950
  6723aa:	c7 46 40 44 99 8a 00 	mov    DWORD PTR [esi+0x40],0x8a9944
  6723b1:	c7 86 94 00 00 00 28 	mov    DWORD PTR [esi+0x94],0x8a9928
  6723b8:	99 8a 00 
  6723bb:	8b 15 c0 2f 8a 00    	mov    edx,DWORD PTR ds:0x8a2fc0
  6723c1:	8d 6e 34             	lea    ebp,[esi+0x34]
  6723c4:	8d 8e b8 00 00 00    	lea    ecx,[esi+0xb8]
  6723ca:	89 11                	mov    DWORD PTR [ecx],edx
  6723cc:	a1 c4 2f 8a 00       	mov    eax,ds:0x8a2fc4
  6723d1:	89 41 04             	mov    DWORD PTR [ecx+0x4],eax
  6723d4:	8b 15 c8 2f 8a 00    	mov    edx,DWORD PTR ds:0x8a2fc8
  6723da:	89 51 08             	mov    DWORD PTR [ecx+0x8],edx
  6723dd:	a1 cc 2f 8a 00       	mov    eax,ds:0x8a2fcc
  6723e2:	8b 54 24 50          	mov    edx,DWORD PTR [esp+0x50]
  6723e6:	33 ff                	xor    edi,edi
  6723e8:	89 41 0c             	mov    DWORD PTR [ecx+0xc],eax
  6723eb:	8b 4c 24 64          	mov    ecx,DWORD PTR [esp+0x64]
  6723ef:	66 8b 44 24 68       	mov    ax,WORD PTR [esp+0x68]
  6723f4:	57                   	push   edi
  6723f5:	89 8e c8 00 00 00    	mov    DWORD PTR [esi+0xc8],ecx
  6723fb:	89 96 cc 00 00 00    	mov    DWORD PTR [esi+0xcc],edx
  672401:	57                   	push   edi
  672402:	53                   	push   ebx
  672403:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  672407:	c6 44 24 54 03       	mov    BYTE PTR [esp+0x54],0x3
  67240c:	89 be d0 00 00 00    	mov    DWORD PTR [esi+0xd0],edi
  672412:	89 be d4 00 00 00    	mov    DWORD PTR [esi+0xd4],edi
  672418:	66 89 86 d8 00 00 00 	mov    WORD PTR [esi+0xd8],ax
  67241f:	66 89 be da 00 00 00 	mov    WORD PTR [esi+0xda],di
  672426:	c7 86 dc 00 00 00 ff 	mov    DWORD PTR [esi+0xdc],0xffffffff
  67242d:	ff ff ff 
  672430:	89 be e0 00 00 00    	mov    DWORD PTR [esi+0xe0],edi
  672436:	e8 65 74 ff ff       	call   0x6698a0
  67243b:	8a 44 24 6c          	mov    al,BYTE PTR [esp+0x6c]
  67243f:	84 c0                	test   al,al
  672441:	c6 44 24 48 04       	mov    BYTE PTR [esp+0x48],0x4
  672446:	74 5c                	je     0x6724a4
  672448:	8b 5e 58             	mov    ebx,DWORD PTR [esi+0x58]
  67244b:	8b cd                	mov    ecx,ebp
  67244d:	e8 be c7 07 00       	call   0x6eec10
  672452:	0f b7 96 d8 00 00 00 	movzx  edx,WORD PTR [esi+0xd8]
  672459:	8b 8e cc 00 00 00    	mov    ecx,DWORD PTR [esi+0xcc]
  67245f:	8b ae c8 00 00 00    	mov    ebp,DWORD PTR [esi+0xc8]
  672465:	c7 44 24 28 b8 94 8a 	mov    DWORD PTR [esp+0x28],0x8a94b8
  67246c:	00 
  67246d:	89 4c 24 2c          	mov    DWORD PTR [esp+0x2c],ecx
  672471:	89 44 24 30          	mov    DWORD PTR [esp+0x30],eax
  672475:	89 5c 24 34          	mov    DWORD PTR [esp+0x34],ebx
  672479:	89 6c 24 38          	mov    DWORD PTR [esp+0x38],ebp
  67247d:	89 54 24 3c          	mov    DWORD PTR [esp+0x3c],edx
  672481:	8d 4c 24 28          	lea    ecx,[esp+0x28]
  672485:	51                   	push   ecx
  672486:	51                   	push   ecx
  672487:	8b c4                	mov    eax,esp
  672489:	8b ce                	mov    ecx,esi
  67248b:	c6 44 24 50 05       	mov    BYTE PTR [esp+0x50],0x5
  672490:	89 64 24 74          	mov    DWORD PTR [esp+0x74],esp
  672494:	c7 00 6e 14 4c 80    	mov    DWORD PTR [eax],0x804c146e
  67249a:	e8 81 21 08 00       	call   0x6f4620
  67249f:	c6 44 24 48 04       	mov    BYTE PTR [esp+0x48],0x4
  6724a4:	57                   	push   edi
  6724a5:	68 05 e9 4d 6e       	push   0x6e4de905
  6724aa:	8d 4c 24 1c          	lea    ecx,[esp+0x1c]
  6724ae:	e8 5d 23 de ff       	call   0x454810
  6724b3:	3b c7                	cmp    eax,edi
  6724b5:	75 0a                	jne    0x6724c1
  6724b7:	6a 01                	push   0x1
  6724b9:	e8 f2 44 fb ff       	call   0x6269b0
  6724be:	83 c4 04             	add    esp,0x4
  6724c1:	80 38 00             	cmp    BYTE PTR [eax],0x0
  6724c4:	74 09                	je     0x6724cf
  6724c6:	6a 01                	push   0x1
  6724c8:	8b ce                	mov    ecx,esi
  6724ca:	e8 51 fd ff ff       	call   0x672220
  6724cf:	57                   	push   edi
  6724d0:	68 0c 3d d8 e9       	push   0xe9d83d0c
  6724d5:	8d 4c 24 1c          	lea    ecx,[esp+0x1c]
  6724d9:	e8 32 23 de ff       	call   0x454810
  6724de:	3b c7                	cmp    eax,edi
  6724e0:	75 0a                	jne    0x6724ec
  6724e2:	6a 01                	push   0x1
  6724e4:	e8 c7 44 fb ff       	call   0x6269b0
  6724e9:	83 c4 04             	add    esp,0x4
  6724ec:	80 38 00             	cmp    BYTE PTR [eax],0x0
  6724ef:	74 49                	je     0x67253a
  6724f1:	8a 96 da 00 00 00    	mov    dl,BYTE PTR [esi+0xda]
  6724f7:	80 e2 01             	and    dl,0x1
  6724fa:	88 54 24 6c          	mov    BYTE PTR [esp+0x6c],dl
  6724fe:	75 3a                	jne    0x67253a
  672500:	57                   	push   edi
  672501:	68 0c 3d d8 e9       	push   0xe9d83d0c
  672506:	8d 8e a4 00 00 00    	lea    ecx,[esi+0xa4]
  67250c:	e8 ff 22 de ff       	call   0x454810
  672511:	3b c7                	cmp    eax,edi
  672513:	75 0a                	jne    0x67251f
  672515:	6a 01                	push   0x1
  672517:	e8 94 44 fb ff       	call   0x6269b0
  67251c:	83 c4 04             	add    esp,0x4
  67251f:	80 38 00             	cmp    BYTE PTR [eax],0x0
  672522:	74 16                	je     0x67253a
  672524:	8d 86 94 00 00 00    	lea    eax,[esi+0x94]
  67252a:	50                   	push   eax
  67252b:	e8 00 3c e1 ff       	call   0x486130
  672530:	83 c4 04             	add    esp,0x4
  672533:	80 8e da 00 00 00 01 	or     BYTE PTR [esi+0xda],0x1
  67253a:	8d 4c 24 14          	lea    ecx,[esp+0x14]
  67253e:	c6 44 24 48 03       	mov    BYTE PTR [esp+0x48],0x3
  672543:	e8 e8 7e de ff       	call   0x45a430
  672548:	8b 4c 24 40          	mov    ecx,DWORD PTR [esp+0x40]
  67254c:	5f                   	pop    edi
  67254d:	8b c6                	mov    eax,esi
  67254f:	5e                   	pop    esi
  672550:	5d                   	pop    ebp
  672551:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  672558:	5b                   	pop    ebx
  672559:	83 c4 3c             	add    esp,0x3c
  67255c:	c2 20 00             	ret    0x20
  67255f:	cc                   	int3
