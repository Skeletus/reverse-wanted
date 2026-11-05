
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

0063b320 <.text+0x23a320>:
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
  63b46f:	8d 4c 24 48          	lea    ecx,[esp+0x48]
  63b473:	e8 f8 fe fe ff       	call   0x62b370
  63b478:	8b 10                	mov    edx,DWORD PTR [eax]
  63b47a:	83 ec 10             	sub    esp,0x10
  63b47d:	8b cc                	mov    ecx,esp
  63b47f:	89 11                	mov    DWORD PTR [ecx],edx
  63b481:	8b 50 04             	mov    edx,DWORD PTR [eax+0x4]
  63b484:	89 51 04             	mov    DWORD PTR [ecx+0x4],edx
  63b487:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  63b48a:	89 64 24 20          	mov    DWORD PTR [esp+0x20],esp
  63b48e:	51                   	push   ecx
  63b48f:	89 41 08             	mov    DWORD PTR [ecx+0x8],eax
  63b492:	8b cc                	mov    ecx,esp
  63b494:	89 64 24 24          	mov    DWORD PTR [esp+0x24],esp
  63b498:	68 9c 7c 8a 00       	push   0x8a7c9c
  63b49d:	e8 1e 6f dc ff       	call   0x4023c0
  63b4a2:	e8 69 16 de ff       	call   0x41cb10
  63b4a7:	8b f8                	mov    edi,eax
  63b4a9:	83 c4 14             	add    esp,0x14
  63b4ac:	85 ff                	test   edi,edi
  63b4ae:	75 5f                	jne    0x63b50f
  63b4b0:	8b 16                	mov    edx,DWORD PTR [esi]
  63b4b2:	8b ce                	mov    ecx,esi
  63b4b4:	ff 52 60             	call   DWORD PTR [edx+0x60]
  63b4b7:	e9 75 01 00 00       	jmp    0x63b631
  63b4bc:	8b 06                	mov    eax,DWORD PTR [esi]
  63b4be:	8b ce                	mov    ecx,esi
  63b4c0:	ff 50 0c             	call   DWORD PTR [eax+0xc]
  63b4c3:	b9 10 00 00 00       	mov    ecx,0x10
  63b4c8:	8d b4 24 94 00 00 00 	lea    esi,[esp+0x94]
  63b4cf:	8d 7c 24 3c          	lea    edi,[esp+0x3c]
  63b4d3:	c7 44 24 38 38 67 8a 	mov    DWORD PTR [esp+0x38],0x8a6738
  63b4da:	00 
  63b4db:	f3 a5                	rep movs DWORD PTR es:[edi],DWORD PTR ds:[esi]
  63b4dd:	89 44 24 7c          	mov    DWORD PTR [esp+0x7c],eax
  63b4e1:	8d 4c 24 38          	lea    ecx,[esp+0x38]
  63b4e5:	51                   	push   ecx
  63b4e6:	51                   	push   ecx
  63b4e7:	8b c4                	mov    eax,esp
  63b4e9:	c6 84 24 64 01 00 00 	mov    BYTE PTR [esp+0x164],0x1
  63b4f0:	01 
  63b4f1:	89 64 24 18          	mov    DWORD PTR [esp+0x18],esp
  63b4f5:	c7 00 c0 21 8c 99    	mov    DWORD PTR [eax],0x998c21c0
  63b4fb:	e8 a0 70 0b 00       	call   0x6f25a0
  63b500:	8b 7c 24 1c          	mov    edi,DWORD PTR [esp+0x1c]
  63b504:	83 c4 08             	add    esp,0x8
  63b507:	c6 84 24 5c 01 00 00 	mov    BYTE PTR [esp+0x15c],0x0
  63b50e:	00 
  63b50f:	8b 45 24             	mov    eax,DWORD PTR [ebp+0x24]
  63b512:	85 c0                	test   eax,eax
  63b514:	74 0b                	je     0x63b521
  63b516:	8b 13                	mov    edx,DWORD PTR [ebx]
  63b518:	8d 45 08             	lea    eax,[ebp+0x8]
  63b51b:	50                   	push   eax
  63b51c:	8b cb                	mov    ecx,ebx
  63b51e:	ff 52 68             	call   DWORD PTR [edx+0x68]
  63b521:	8b 45 20             	mov    eax,DWORD PTR [ebp+0x20]
  63b524:	85 c0                	test   eax,eax
  63b526:	74 07                	je     0x63b52f
  63b528:	8b 03                	mov    eax,DWORD PTR [ebx]
  63b52a:	8b cb                	mov    ecx,ebx
  63b52c:	ff 50 28             	call   DWORD PTR [eax+0x28]
  63b52f:	85 ff                	test   edi,edi
  63b531:	0f 84 fa 00 00 00    	je     0x63b631
  63b537:	d9 45 1c             	fld    DWORD PTR [ebp+0x1c]
  63b53a:	d8 1d 68 09 89 00    	fcomp  DWORD PTR ds:0x890968
  63b540:	df e0                	fnstsw ax
  63b542:	f6 c4 41             	test   ah,0x41
  63b545:	75 73                	jne    0x63b5ba
  63b547:	8d 4d 38             	lea    ecx,[ebp+0x38]
  63b54a:	8b 11                	mov    edx,DWORD PTR [ecx]
  63b54c:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  63b54f:	8b 49 08             	mov    ecx,DWORD PTR [ecx+0x8]
  63b552:	89 54 24 1c          	mov    DWORD PTR [esp+0x1c],edx
  63b556:	89 44 24 20          	mov    DWORD PTR [esp+0x20],eax
  63b55a:	8d 55 48             	lea    edx,[ebp+0x48]
  63b55d:	8b 02                	mov    eax,DWORD PTR [edx]
  63b55f:	89 4c 24 24          	mov    DWORD PTR [esp+0x24],ecx
  63b563:	8b 4a 04             	mov    ecx,DWORD PTR [edx+0x4]
  63b566:	8b 52 08             	mov    edx,DWORD PTR [edx+0x8]
  63b569:	89 44 24 28          	mov    DWORD PTR [esp+0x28],eax
  63b56d:	8b 45 1c             	mov    eax,DWORD PTR [ebp+0x1c]
  63b570:	89 4c 24 2c          	mov    DWORD PTR [esp+0x2c],ecx
  63b574:	50                   	push   eax
  63b575:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  63b579:	51                   	push   ecx
  63b57a:	89 54 24 38          	mov    DWORD PTR [esp+0x38],edx
  63b57e:	e8 2d 66 dc ff       	call   0x401bb0
  63b583:	8b 55 1c             	mov    edx,DWORD PTR [ebp+0x1c]
  63b586:	52                   	push   edx
  63b587:	8d 44 24 34          	lea    eax,[esp+0x34]
  63b58b:	50                   	push   eax
  63b58c:	e8 1f 66 dc ff       	call   0x401bb0
  63b591:	8b 17                	mov    edx,DWORD PTR [edi]
  63b593:	83 c4 10             	add    esp,0x10
  63b596:	8b cf                	mov    ecx,edi
  63b598:	ff 52 54             	call   DWORD PTR [edx+0x54]
  63b59b:	8b 10                	mov    edx,DWORD PTR [eax]
  63b59d:	8d 4c 24 1c          	lea    ecx,[esp+0x1c]
  63b5a1:	51                   	push   ecx
  63b5a2:	8b c8                	mov    ecx,eax
  63b5a4:	ff 52 60             	call   DWORD PTR [edx+0x60]
  63b5a7:	8b 17                	mov    edx,DWORD PTR [edi]
  63b5a9:	8b cf                	mov    ecx,edi
  63b5ab:	ff 52 54             	call   DWORD PTR [edx+0x54]
  63b5ae:	8b 10                	mov    edx,DWORD PTR [eax]
  63b5b0:	8d 4c 24 28          	lea    ecx,[esp+0x28]
  63b5b4:	51                   	push   ecx
  63b5b5:	8b c8                	mov    ecx,eax
  63b5b7:	ff 52 64             	call   DWORD PTR [edx+0x64]
  63b5ba:	8b 13                	mov    edx,DWORD PTR [ebx]
  63b5bc:	8b cb                	mov    ecx,ebx
  63b5be:	ff 52 20             	call   DWORD PTR [edx+0x20]
  63b5c1:	8b f0                	mov    esi,eax
  63b5c3:	85 f6                	test   esi,esi
  63b5c5:	74 0b                	je     0x63b5d2
  63b5c7:	8b 06                	mov    eax,DWORD PTR [esi]
  63b5c9:	8b ce                	mov    ecx,esi
  63b5cb:	ff 50 24             	call   DWORD PTR [eax+0x24]
  63b5ce:	84 c0                	test   al,al
  63b5d0:	75 5f                	jne    0x63b631
  63b5d2:	8b 45 14             	mov    eax,DWORD PTR [ebp+0x14]
  63b5d5:	3b 05 bc dd 91 00    	cmp    eax,DWORD PTR ds:0x91ddbc
  63b5db:	74 54                	je     0x63b631
  63b5dd:	85 f6                	test   esi,esi
  63b5df:	74 50                	je     0x63b631
  63b5e1:	8d 4c 24 14          	lea    ecx,[esp+0x14]
  63b5e5:	51                   	push   ecx
  63b5e6:	8b cf                	mov    ecx,edi
  63b5e8:	e8 13 e6 fe ff       	call   0x629c00
  63b5ed:	84 c0                	test   al,al
  63b5ef:	74 40                	je     0x63b631
  63b5f1:	8d 54 24 10          	lea    edx,[esp+0x10]
  63b5f5:	52                   	push   edx
  63b5f6:	8b ce                	mov    ecx,esi
  63b5f8:	e8 03 e6 fe ff       	call   0x629c00
  63b5fd:	84 c0                	test   al,al
  63b5ff:	74 30                	je     0x63b631
  63b601:	8b 54 24 14          	mov    edx,DWORD PTR [esp+0x14]
  63b605:	6a 02                	push   0x2
  63b607:	6a 00                	push   0x0
  63b609:	6a 00                	push   0x0
  63b60b:	51                   	push   ecx
  63b60c:	8b 4d 14             	mov    ecx,DWORD PTR [ebp+0x14]
  63b60f:	8b c4                	mov    eax,esp
  63b611:	89 64 24 28          	mov    DWORD PTR [esp+0x28],esp
  63b615:	52                   	push   edx
  63b616:	8b 54 24 24          	mov    edx,DWORD PTR [esp+0x24]
  63b61a:	51                   	push   ecx
  63b61b:	89 08                	mov    DWORD PTR [eax],ecx
  63b61d:	8b 4d 14             	mov    ecx,DWORD PTR [ebp+0x14]
  63b620:	8b c4                	mov    eax,esp
  63b622:	89 64 24 30          	mov    DWORD PTR [esp+0x30],esp
  63b626:	52                   	push   edx
  63b627:	89 08                	mov    DWORD PTR [eax],ecx
  63b629:	e8 c2 62 03 00       	call   0x6718f0
  63b62e:	83 c4 1c             	add    esp,0x1c
  63b631:	8b 8c 24 54 01 00 00 	mov    ecx,DWORD PTR [esp+0x154]
  63b638:	5f                   	pop    edi
  63b639:	5e                   	pop    esi
  63b63a:	c7 45 00 f8 66 8a 00 	mov    DWORD PTR [ebp+0x0],0x8a66f8
  63b641:	5d                   	pop    ebp
  63b642:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  63b649:	5b                   	pop    ebx
  63b64a:	81 c4 50 01 00 00    	add    esp,0x150
  63b650:	c3                   	ret
  63b651:	cc                   	int3
  63b652:	cc                   	int3
  63b653:	cc                   	int3
  63b654:	cc                   	int3
  63b655:	cc                   	int3
  63b656:	cc                   	int3
  63b657:	cc                   	int3
  63b658:	cc                   	int3
  63b659:	cc                   	int3
  63b65a:	cc                   	int3
  63b65b:	cc                   	int3
  63b65c:	cc                   	int3
  63b65d:	cc                   	int3
  63b65e:	cc                   	int3
  63b65f:	cc                   	int3
  63b660:	6a ff                	push   0xffffffff
  63b662:	68 e8 94 87 00       	push   0x8794e8
  63b667:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  63b66d:	50                   	push   eax
  63b66e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  63b675:	51                   	push   ecx
  63b676:	56                   	push   esi
  63b677:	8b f1                	mov    esi,ecx
  63b679:	89 74 24 04          	mov    DWORD PTR [esp+0x4],esi
  63b67d:	c7 46 04 40 00 00 00 	mov    DWORD PTR [esi+0x4],0x40
  63b684:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  63b688:	8b 54 24 1c          	mov    edx,DWORD PTR [esp+0x1c]
  63b68c:	8d 46 08             	lea    eax,[esi+0x8]
  63b68f:	89 08                	mov    DWORD PTR [eax],ecx
  63b691:	8b 4c 24 20          	mov    ecx,DWORD PTR [esp+0x20]
  63b695:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  63b698:	8b 54 24 24          	mov    edx,DWORD PTR [esp+0x24]
  63b69c:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  63b69f:	8b 4c 24 28          	mov    ecx,DWORD PTR [esp+0x28]
  63b6a3:	8d 46 18             	lea    eax,[esi+0x18]
  63b6a6:	89 08                	mov    DWORD PTR [eax],ecx
  63b6a8:	8b 4c 24 30          	mov    ecx,DWORD PTR [esp+0x30]
  63b6ac:	89 56 14             	mov    DWORD PTR [esi+0x14],edx
  63b6af:	8b 54 24 2c          	mov    edx,DWORD PTR [esp+0x2c]
  63b6b3:	89 50 04             	mov    DWORD PTR [eax+0x4],edx
  63b6b6:	8b 54 24 34          	mov    edx,DWORD PTR [esp+0x34]
  63b6ba:	89 48 08             	mov    DWORD PTR [eax+0x8],ecx
  63b6bd:	8b 4c 24 3c          	mov    ecx,DWORD PTR [esp+0x3c]
  63b6c1:	89 50 0c             	mov    DWORD PTR [eax+0xc],edx
  63b6c4:	8a 44 24 38          	mov    al,BYTE PTR [esp+0x38]
  63b6c8:	88 46 28             	mov    BYTE PTR [esi+0x28],al
  63b6cb:	8b 44 24 40          	mov    eax,DWORD PTR [esp+0x40]
  63b6cf:	85 c0                	test   eax,eax
  63b6d1:	c7 44 24 10 00 00 00 	mov    DWORD PTR [esp+0x10],0x0
  63b6d8:	00 
  63b6d9:	c7 06 a8 7c 8a 00    	mov    DWORD PTR [esi],0x8a7ca8
  63b6df:	89 4e 2c             	mov    DWORD PTR [esi+0x2c],ecx
  63b6e2:	89 46 30             	mov    DWORD PTR [esi+0x30],eax
  63b6e5:	0f 84 82 00 00 00    	je     0x63b76d
  63b6eb:	8b 15 bc fe 92 00    	mov    edx,DWORD PTR ds:0x92febc
  63b6f1:	50                   	push   eax
  63b6f2:	a1 b4 fe 92 00       	mov    eax,ds:0x92feb4
  63b6f7:	8d 0c d0             	lea    ecx,[eax+edx*8]
  63b6fa:	51                   	push   ecx
  63b6fb:	50                   	push   eax
  63b6fc:	e8 ef 9a f9 ff       	call   0x5d51f0
  63b701:	83 c4 0c             	add    esp,0xc
  63b704:	85 c0                	test   eax,eax
  63b706:	74 65                	je     0x63b76d
  63b708:	57                   	push   edi
  63b709:	8b 78 04             	mov    edi,DWORD PTR [eax+0x4]
  63b70c:	85 ff                	test   edi,edi
  63b70e:	74 48                	je     0x63b758
  63b710:	8b 46 14             	mov    eax,DWORD PTR [esi+0x14]
  63b713:	85 c0                	test   eax,eax
  63b715:	74 3a                	je     0x63b751
  63b717:	8b 15 1c 05 93 00    	mov    edx,DWORD PTR ds:0x93051c
  63b71d:	50                   	push   eax
  63b71e:	a1 14 05 93 00       	mov    eax,ds:0x930514
  63b723:	8d 0c d0             	lea    ecx,[eax+edx*8]
  63b726:	51                   	push   ecx
  63b727:	50                   	push   eax
  63b728:	e8 c3 9a f9 ff       	call   0x5d51f0
  63b72d:	83 c4 0c             	add    esp,0xc
  63b730:	85 c0                	test   eax,eax
  63b732:	74 1d                	je     0x63b751
  63b734:	8b 40 04             	mov    eax,DWORD PTR [eax+0x4]
  63b737:	85 c0                	test   eax,eax
  63b739:	74 16                	je     0x63b751
  63b73b:	8b 10                	mov    edx,DWORD PTR [eax]
  63b73d:	55                   	push   ebp
  63b73e:	8b c8                	mov    ecx,eax
  63b740:	ff 52 0c             	call   DWORD PTR [edx+0xc]
  63b743:	8b e8                	mov    ebp,eax
  63b745:	8b 07                	mov    eax,DWORD PTR [edi]
  63b747:	8b cf                	mov    ecx,edi
  63b749:	ff 50 70             	call   DWORD PTR [eax+0x70]
  63b74c:	3b e8                	cmp    ebp,eax
  63b74e:	5d                   	pop    ebp
  63b74f:	75 07                	jne    0x63b758
  63b751:	c7 46 14 00 00 00 00 	mov    DWORD PTR [esi+0x14],0x0
  63b758:	5f                   	pop    edi
  63b759:	8b c6                	mov    eax,esi
  63b75b:	5e                   	pop    esi
  63b75c:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  63b760:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  63b767:	83 c4 10             	add    esp,0x10
  63b76a:	c2 2c 00             	ret    0x2c
  63b76d:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  63b771:	8b c6                	mov    eax,esi
  63b773:	5e                   	pop    esi
  63b774:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  63b77b:	83 c4 10             	add    esp,0x10
  63b77e:	c2 2c 00             	ret    0x2c
  63b781:	cc                   	int3
  63b782:	cc                   	int3
  63b783:	cc                   	int3
  63b784:	cc                   	int3
  63b785:	cc                   	int3
  63b786:	cc                   	int3
  63b787:	cc                   	int3
  63b788:	cc                   	int3
  63b789:	cc                   	int3
  63b78a:	cc                   	int3
  63b78b:	cc                   	int3
  63b78c:	cc                   	int3
  63b78d:	cc                   	int3
  63b78e:	cc                   	int3
  63b78f:	cc                   	int3
