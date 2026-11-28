
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

006a83b0 <.text+0x2a73b0>:
  6a83b0:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  6a83b6:	6a ff                	push   0xffffffff
  6a83b8:	68 00 ce 87 00       	push   0x87ce00
  6a83bd:	50                   	push   eax
  6a83be:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  6a83c5:	83 ec 28             	sub    esp,0x28
  6a83c8:	53                   	push   ebx
  6a83c9:	55                   	push   ebp
  6a83ca:	56                   	push   esi
  6a83cb:	8b 74 24 44          	mov    esi,DWORD PTR [esp+0x44]
  6a83cf:	8b e9                	mov    ebp,ecx
  6a83d1:	8b 4e 1c             	mov    ecx,DWORD PTR [esi+0x1c]
  6a83d4:	f6 c1 10             	test   cl,0x10
  6a83d7:	8b 45 ec             	mov    eax,DWORD PTR [ebp-0x14]
  6a83da:	8b 40 08             	mov    eax,DWORD PTR [eax+0x8]
  6a83dd:	0f 84 8c 00 00 00    	je     0x6a846f
  6a83e3:	39 46 3c             	cmp    DWORD PTR [esi+0x3c],eax
  6a83e6:	0f 85 83 00 00 00    	jne    0x6a846f
  6a83ec:	8b 46 7c             	mov    eax,DWORD PTR [esi+0x7c]
  6a83ef:	57                   	push   edi
  6a83f0:	50                   	push   eax
  6a83f1:	8d 4c 24 14          	lea    ecx,[esp+0x14]
  6a83f5:	e8 66 12 04 00       	call   0x6e9660
  6a83fa:	d9 46 28             	fld    DWORD PTR [esi+0x28]
  6a83fd:	d9 46 24             	fld    DWORD PTR [esi+0x24]
  6a8400:	8d 7e 20             	lea    edi,[esi+0x20]
  6a8403:	d9 07                	fld    DWORD PTR [edi]
  6a8405:	c7 44 24 40 00 00 00 	mov    DWORD PTR [esp+0x40],0x0
  6a840c:	00 
  6a840d:	d9 c0                	fld    st(0)
  6a840f:	d8 c9                	fmul   st,st(1)
  6a8411:	d9 c2                	fld    st(2)
  6a8413:	d8 cb                	fmul   st,st(3)
  6a8415:	de c1                	faddp  st(1),st
  6a8417:	d9 c3                	fld    st(3)
  6a8419:	d8 cc                	fmul   st,st(4)
  6a841b:	de c1                	faddp  st(1),st
  6a841d:	d9 5c 24 48          	fstp   DWORD PTR [esp+0x48]
  6a8421:	8b 4c 24 48          	mov    ecx,DWORD PTR [esp+0x48]
  6a8425:	dd d8                	fstp   st(0)
  6a8427:	51                   	push   ecx
  6a8428:	dd d8                	fstp   st(0)
  6a842a:	dd d8                	fstp   st(0)
  6a842c:	e8 4f da f1 ff       	call   0x5c5e80
  6a8431:	8b 56 4c             	mov    edx,DWORD PTR [esi+0x4c]
  6a8434:	d9 5c 24 4c          	fstp   DWORD PTR [esp+0x4c]
  6a8438:	8b 4c 24 4c          	mov    ecx,DWORD PTR [esp+0x4c]
  6a843c:	83 c4 04             	add    esp,0x4
  6a843f:	52                   	push   edx
  6a8440:	68 aa bd 77 d1       	push   0xd177bdaa
  6a8445:	8d 46 10             	lea    eax,[esi+0x10]
  6a8448:	50                   	push   eax
  6a8449:	57                   	push   edi
  6a844a:	56                   	push   esi
  6a844b:	51                   	push   ecx
  6a844c:	8d 54 24 28          	lea    edx,[esp+0x28]
  6a8450:	52                   	push   edx
  6a8451:	8d 4d b8             	lea    ecx,[ebp-0x48]
  6a8454:	e8 77 f7 ff ff       	call   0x6a7bd0
  6a8459:	8d 4c 24 10          	lea    ecx,[esp+0x10]
  6a845d:	8a d8                	mov    bl,al
  6a845f:	c7 44 24 40 ff ff ff 	mov    DWORD PTR [esp+0x40],0xffffffff
  6a8466:	ff 
  6a8467:	e8 c4 1f db ff       	call   0x45a430
  6a846c:	5f                   	pop    edi
  6a846d:	eb 5a                	jmp    0x6a84c9
  6a846f:	f6 c1 40             	test   cl,0x40
  6a8472:	74 59                	je     0x6a84cd
  6a8474:	39 46 4c             	cmp    DWORD PTR [esi+0x4c],eax
  6a8477:	75 54                	jne    0x6a84cd
  6a8479:	8b 46 0c             	mov    eax,DWORD PTR [esi+0xc]
  6a847c:	50                   	push   eax
  6a847d:	8d 4c 24 24          	lea    ecx,[esp+0x24]
  6a8481:	e8 da 11 04 00       	call   0x6e9660
  6a8486:	8b 4e 3c             	mov    ecx,DWORD PTR [esi+0x3c]
  6a8489:	51                   	push   ecx
  6a848a:	68 aa bd 77 d1       	push   0xd177bdaa
  6a848f:	8d 56 10             	lea    edx,[esi+0x10]
  6a8492:	52                   	push   edx
  6a8493:	8d 46 20             	lea    eax,[esi+0x20]
  6a8496:	50                   	push   eax
  6a8497:	56                   	push   esi
  6a8498:	50                   	push   eax
  6a8499:	c7 44 24 54 01 00 00 	mov    DWORD PTR [esp+0x54],0x1
  6a84a0:	00 
  6a84a1:	e8 da 7c d6 ff       	call   0x410180
  6a84a6:	d9 1c 24             	fstp   DWORD PTR [esp]
  6a84a9:	8d 44 24 38          	lea    eax,[esp+0x38]
  6a84ad:	50                   	push   eax
  6a84ae:	8d 4d b8             	lea    ecx,[ebp-0x48]
  6a84b1:	e8 1a f7 ff ff       	call   0x6a7bd0
  6a84b6:	8d 4c 24 20          	lea    ecx,[esp+0x20]
  6a84ba:	8a d8                	mov    bl,al
  6a84bc:	c7 44 24 3c ff ff ff 	mov    DWORD PTR [esp+0x3c],0xffffffff
  6a84c3:	ff 
  6a84c4:	e8 67 1f db ff       	call   0x45a430
  6a84c9:	84 db                	test   bl,bl
  6a84cb:	75 08                	jne    0x6a84d5
  6a84cd:	56                   	push   esi
  6a84ce:	8b cd                	mov    ecx,ebp
  6a84d0:	e8 1b 36 ff ff       	call   0x69baf0
  6a84d5:	8b 4c 24 34          	mov    ecx,DWORD PTR [esp+0x34]
  6a84d9:	5e                   	pop    esi
  6a84da:	5d                   	pop    ebp
  6a84db:	5b                   	pop    ebx
  6a84dc:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  6a84e3:	83 c4 34             	add    esp,0x34
  6a84e6:	c2 04 00             	ret    0x4
  6a84e9:	cc                   	int3
  6a84ea:	cc                   	int3
  6a84eb:	cc                   	int3
  6a84ec:	cc                   	int3
  6a84ed:	cc                   	int3
  6a84ee:	cc                   	int3
  6a84ef:	cc                   	int3
  6a84f0:	6a ff                	push   0xffffffff
  6a84f2:	68 22 ce 87 00       	push   0x87ce22
  6a84f7:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  6a84fd:	50                   	push   eax
  6a84fe:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  6a8505:	51                   	push   ecx
  6a8506:	56                   	push   esi
  6a8507:	6a 00                	push   0x0
  6a8509:	68 ec 00 00 00       	push   0xec
  6a850e:	b9 30 5b 92 00       	mov    ecx,0x925b30
  6a8513:	e8 b8 a4 f2 ff       	call   0x5d29d0
  6a8518:	8b f0                	mov    esi,eax
  6a851a:	89 74 24 04          	mov    DWORD PTR [esp+0x4],esi
  6a851e:	85 f6                	test   esi,esi
  6a8520:	c7 44 24 10 00 00 00 	mov    DWORD PTR [esp+0x10],0x0
  6a8527:	00 
  6a8528:	74 32                	je     0x6a855c
  6a852a:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  6a852e:	50                   	push   eax
  6a852f:	8b ce                	mov    ecx,esi
  6a8531:	e8 ca 33 ff ff       	call   0x69b900
  6a8536:	c7 06 48 b5 8a 00    	mov    DWORD PTR [esi],0x8ab548
  6a853c:	c7 46 08 3c b5 8a 00 	mov    DWORD PTR [esi+0x8],0x8ab53c
  6a8543:	c7 46 48 38 b5 8a 00 	mov    DWORD PTR [esi+0x48],0x8ab538
  6a854a:	8b c6                	mov    eax,esi
  6a854c:	5e                   	pop    esi
  6a854d:	8b 4c 24 04          	mov    ecx,DWORD PTR [esp+0x4]
  6a8551:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  6a8558:	83 c4 10             	add    esp,0x10
  6a855b:	c3                   	ret
  6a855c:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  6a8560:	33 c0                	xor    eax,eax
  6a8562:	5e                   	pop    esi
  6a8563:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  6a856a:	83 c4 10             	add    esp,0x10
  6a856d:	c3                   	ret
  6a856e:	cc                   	int3
  6a856f:	cc                   	int3
