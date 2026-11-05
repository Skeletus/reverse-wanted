
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

006772c0 <.text+0x2762c0>:
  6772c0:	83 ec 14             	sub    esp,0x14
  6772c3:	57                   	push   edi
  6772c4:	8b f9                	mov    edi,ecx
  6772c6:	8b 87 70 ff ff ff    	mov    eax,DWORD PTR [edi-0x90]
  6772cc:	8d 8f 70 ff ff ff    	lea    ecx,[edi-0x90]
  6772d2:	ff 50 74             	call   DWORD PTR [eax+0x74]
  6772d5:	85 c0                	test   eax,eax
  6772d7:	0f 84 35 01 00 00    	je     0x677412
  6772dd:	56                   	push   esi
  6772de:	8b 74 24 20          	mov    esi,DWORD PTR [esp+0x20]
  6772e2:	d9 46 28             	fld    DWORD PTR [esi+0x28]
  6772e5:	d9 46 24             	fld    DWORD PTR [esi+0x24]
  6772e8:	d9 46 20             	fld    DWORD PTR [esi+0x20]
  6772eb:	d9 c0                	fld    st(0)
  6772ed:	d8 c9                	fmul   st,st(1)
  6772ef:	d9 c2                	fld    st(2)
  6772f1:	d8 cb                	fmul   st,st(3)
  6772f3:	de c1                	faddp  st(1),st
  6772f5:	d9 c3                	fld    st(3)
  6772f7:	d8 cc                	fmul   st,st(4)
  6772f9:	de c1                	faddp  st(1),st
  6772fb:	d9 5c 24 20          	fstp   DWORD PTR [esp+0x20]
  6772ff:	8b 4c 24 20          	mov    ecx,DWORD PTR [esp+0x20]
  677303:	dd d8                	fstp   st(0)
  677305:	51                   	push   ecx
  677306:	dd d8                	fstp   st(0)
  677308:	dd d8                	fstp   st(0)
  67730a:	e8 71 eb f4 ff       	call   0x5c5e80
  67730f:	d9 54 24 24          	fst    DWORD PTR [esp+0x24]
  677313:	83 c4 04             	add    esp,0x4
  677316:	d8 1d 6c 09 89 00    	fcomp  DWORD PTR ds:0x89096c
  67731c:	df e0                	fnstsw ax
  67731e:	f6 c4 05             	test   ah,0x5
  677321:	0f 8b ea 00 00 00    	jnp    0x677411
  677327:	8b 16                	mov    edx,DWORD PTR [esi]
  677329:	8b 46 04             	mov    eax,DWORD PTR [esi+0x4]
  67732c:	8b 4e 08             	mov    ecx,DWORD PTR [esi+0x8]
  67732f:	89 54 24 0c          	mov    DWORD PTR [esp+0xc],edx
  677333:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  677337:	8b 44 24 0c          	mov    eax,DWORD PTR [esp+0xc]
  67733b:	89 4c 24 14          	mov    DWORD PTR [esp+0x14],ecx
  67733f:	8b 4c 24 10          	mov    ecx,DWORD PTR [esp+0x10]
  677343:	8d 97 80 00 00 00    	lea    edx,[edi+0x80]
  677349:	89 02                	mov    DWORD PTR [edx],eax
  67734b:	8b 44 24 14          	mov    eax,DWORD PTR [esp+0x14]
  67734f:	89 4a 04             	mov    DWORD PTR [edx+0x4],ecx
  677352:	89 42 08             	mov    DWORD PTR [edx+0x8],eax
  677355:	8b 87 78 ff ff ff    	mov    eax,DWORD PTR [edi-0x88]
  67735b:	c7 44 24 18 00 00 80 	mov    DWORD PTR [esp+0x18],0x3f800000
  677362:	3f 
  677363:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  677367:	89 4a 0c             	mov    DWORD PTR [edx+0xc],ecx
  67736a:	39 46 3c             	cmp    DWORD PTR [esi+0x3c],eax
  67736d:	53                   	push   ebx
  67736e:	75 52                	jne    0x6773c2
  677370:	8d 56 50             	lea    edx,[esi+0x50]
  677373:	8b 0a                	mov    ecx,DWORD PTR [edx]
  677375:	8d 47 60             	lea    eax,[edi+0x60]
  677378:	89 08                	mov    DWORD PTR [eax],ecx
  67737a:	8b 4a 04             	mov    ecx,DWORD PTR [edx+0x4]
  67737d:	89 48 04             	mov    DWORD PTR [eax+0x4],ecx
  677380:	8b 52 08             	mov    edx,DWORD PTR [edx+0x8]
  677383:	89 50 08             	mov    DWORD PTR [eax+0x8],edx
  677386:	8b 5e 1c             	mov    ebx,DWORD PTR [esi+0x1c]
  677389:	8b 4e 4c             	mov    ecx,DWORD PTR [esi+0x4c]
  67738c:	8b 46 5c             	mov    eax,DWORD PTR [esi+0x5c]
  67738f:	c1 e3 1d             	shl    ebx,0x1d
  677392:	51                   	push   ecx
  677393:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  677397:	c1 fb 1d             	sar    ebx,0x1d
  67739a:	e8 a1 39 da ff       	call   0x41ad40
  67739f:	8b 54 24 28          	mov    edx,DWORD PTR [esp+0x28]
  6773a3:	83 c4 04             	add    esp,0x4
  6773a6:	50                   	push   eax
  6773a7:	8b 44 24 10          	mov    eax,DWORD PTR [esp+0x10]
  6773ab:	53                   	push   ebx
  6773ac:	52                   	push   edx
  6773ad:	50                   	push   eax
  6773ae:	8d 8f 44 ff ff ff    	lea    ecx,[edi-0xbc]
  6773b4:	e8 77 2a ff ff       	call   0x669e30
  6773b9:	5b                   	pop    ebx
  6773ba:	5e                   	pop    esi
  6773bb:	5f                   	pop    edi
  6773bc:	83 c4 14             	add    esp,0x14
  6773bf:	c2 04 00             	ret    0x4
  6773c2:	39 46 4c             	cmp    DWORD PTR [esi+0x4c],eax
  6773c5:	75 49                	jne    0x677410
  6773c7:	8d 4e 60             	lea    ecx,[esi+0x60]
  6773ca:	8b 01                	mov    eax,DWORD PTR [ecx]
  6773cc:	8d 57 60             	lea    edx,[edi+0x60]
  6773cf:	89 02                	mov    DWORD PTR [edx],eax
  6773d1:	8b 41 04             	mov    eax,DWORD PTR [ecx+0x4]
  6773d4:	89 42 04             	mov    DWORD PTR [edx+0x4],eax
  6773d7:	8b 49 08             	mov    ecx,DWORD PTR [ecx+0x8]
  6773da:	89 4a 08             	mov    DWORD PTR [edx+0x8],ecx
  6773dd:	8b 5e 1c             	mov    ebx,DWORD PTR [esi+0x1c]
  6773e0:	8b 46 3c             	mov    eax,DWORD PTR [esi+0x3c]
  6773e3:	8b 56 6c             	mov    edx,DWORD PTR [esi+0x6c]
  6773e6:	c1 e3 1d             	shl    ebx,0x1d
  6773e9:	50                   	push   eax
  6773ea:	89 54 24 10          	mov    DWORD PTR [esp+0x10],edx
  6773ee:	c1 fb 1d             	sar    ebx,0x1d
  6773f1:	e8 4a 39 da ff       	call   0x41ad40
  6773f6:	8b 4c 24 28          	mov    ecx,DWORD PTR [esp+0x28]
  6773fa:	8b 54 24 10          	mov    edx,DWORD PTR [esp+0x10]
  6773fe:	83 c4 04             	add    esp,0x4
  677401:	50                   	push   eax
  677402:	53                   	push   ebx
  677403:	51                   	push   ecx
  677404:	52                   	push   edx
  677405:	8d 8f 44 ff ff ff    	lea    ecx,[edi-0xbc]
  67740b:	e8 20 2a ff ff       	call   0x669e30
  677410:	5b                   	pop    ebx
  677411:	5e                   	pop    esi
  677412:	5f                   	pop    edi
  677413:	83 c4 14             	add    esp,0x14
  677416:	c2 04 00             	ret    0x4
  677419:	cc                   	int3
  67741a:	cc                   	int3
  67741b:	cc                   	int3
  67741c:	cc                   	int3
  67741d:	cc                   	int3
  67741e:	cc                   	int3
  67741f:	cc                   	int3
  677420:	56                   	push   esi
  677421:	8b f1                	mov    esi,ecx
  677423:	e8 48 98 ff ff       	call   0x670c70
  677428:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  67742d:	74 13                	je     0x677442
  67742f:	85 f6                	test   esi,esi
  677431:	74 0f                	je     0x677442
  677433:	6a 00                	push   0x0
  677435:	6a 4c                	push   0x4c
  677437:	56                   	push   esi
  677438:	b9 30 5b 92 00       	mov    ecx,0x925b30
  67743d:	e8 2e 8f f5 ff       	call   0x5d0370
  677442:	8b c6                	mov    eax,esi
  677444:	5e                   	pop    esi
  677445:	c2 04 00             	ret    0x4
  677448:	cc                   	int3
  677449:	cc                   	int3
  67744a:	cc                   	int3
  67744b:	cc                   	int3
  67744c:	cc                   	int3
  67744d:	cc                   	int3
  67744e:	cc                   	int3
  67744f:	cc                   	int3
  677450:	56                   	push   esi
  677451:	8b f1                	mov    esi,ecx
  677453:	e8 98 98 ff ff       	call   0x670cf0
  677458:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  67745d:	74 16                	je     0x677475
  67745f:	85 f6                	test   esi,esi
  677461:	74 12                	je     0x677475
  677463:	6a 00                	push   0x0
  677465:	68 48 01 00 00       	push   0x148
  67746a:	56                   	push   esi
  67746b:	b9 30 5b 92 00       	mov    ecx,0x925b30
  677470:	e8 fb 8e f5 ff       	call   0x5d0370
  677475:	8b c6                	mov    eax,esi
  677477:	5e                   	pop    esi
  677478:	c2 04 00             	ret    0x4
  67747b:	cc                   	int3
  67747c:	cc                   	int3
  67747d:	cc                   	int3
  67747e:	cc                   	int3
  67747f:	cc                   	int3
  677480:	6a ff                	push   0xffffffff
  677482:	68 98 aa 87 00       	push   0x87aa98
  677487:	64 a1 00 00 00 00    	mov    eax,fs:0x0
  67748d:	50                   	push   eax
  67748e:	64 89 25 00 00 00 00 	mov    DWORD PTR fs:0x0,esp
  677495:	51                   	push   ecx
  677496:	8b 44 24 18          	mov    eax,DWORD PTR [esp+0x18]
  67749a:	56                   	push   esi
  67749b:	8b f1                	mov    esi,ecx
  67749d:	8b 4c 24 18          	mov    ecx,DWORD PTR [esp+0x18]
  6774a1:	50                   	push   eax
  6774a2:	51                   	push   ecx
  6774a3:	8b ce                	mov    ecx,esi
  6774a5:	89 74 24 0c          	mov    DWORD PTR [esp+0xc],esi
  6774a9:	e8 42 a3 ff ff       	call   0x6717f0
  6774ae:	33 c0                	xor    eax,eax
  6774b0:	89 46 48             	mov    DWORD PTR [esi+0x48],eax
  6774b3:	89 44 24 10          	mov    DWORD PTR [esp+0x10],eax
  6774b7:	8b 46 34             	mov    eax,DWORD PTR [esi+0x34]
  6774ba:	c7 06 2c 9a 8a 00    	mov    DWORD PTR [esi],0x8a9a2c
  6774c0:	c7 46 08 24 9a 8a 00 	mov    DWORD PTR [esi+0x8],0x8a9a24
  6774c7:	8b 48 04             	mov    ecx,DWORD PTR [eax+0x4]
  6774ca:	68 e0 40 40 00       	push   0x4040e0
  6774cf:	e8 1c e5 f5 ff       	call   0x5d59f0
  6774d4:	8b 4c 24 08          	mov    ecx,DWORD PTR [esp+0x8]
  6774d8:	89 46 48             	mov    DWORD PTR [esi+0x48],eax
  6774db:	8b c6                	mov    eax,esi
  6774dd:	5e                   	pop    esi
  6774de:	64 89 0d 00 00 00 00 	mov    DWORD PTR fs:0x0,ecx
  6774e5:	83 c4 10             	add    esp,0x10
  6774e8:	c2 08 00             	ret    0x8
  6774eb:	cc                   	int3
  6774ec:	cc                   	int3
  6774ed:	cc                   	int3
  6774ee:	cc                   	int3
  6774ef:	cc                   	int3
  6774f0:	83 e9 08             	sub    ecx,0x8
  6774f3:	e9 08 00 00 00       	jmp    0x677500
  6774f8:	cc                   	int3
  6774f9:	cc                   	int3
  6774fa:	cc                   	int3
  6774fb:	cc                   	int3
  6774fc:	cc                   	int3
  6774fd:	cc                   	int3
  6774fe:	cc                   	int3
  6774ff:	cc                   	int3
  677500:	56                   	push   esi
  677501:	8b f1                	mov    esi,ecx
  677503:	e8 b8 d7 d9 ff       	call   0x414cc0
  677508:	f6 44 24 08 01       	test   BYTE PTR [esp+0x8],0x1
  67750d:	74 13                	je     0x677522
  67750f:	85 f6                	test   esi,esi
  677511:	74 0f                	je     0x677522
  677513:	6a 00                	push   0x0
  677515:	6a 4c                	push   0x4c
  677517:	56                   	push   esi
  677518:	b9 30 5b 92 00       	mov    ecx,0x925b30
  67751d:	e8 4e 8e f5 ff       	call   0x5d0370
  677522:	8b c6                	mov    eax,esi
  677524:	5e                   	pop    esi
  677525:	c2 04 00             	ret    0x4
  677528:	cc                   	int3
  677529:	cc                   	int3
  67752a:	cc                   	int3
  67752b:	cc                   	int3
  67752c:	cc                   	int3
  67752d:	cc                   	int3
  67752e:	cc                   	int3
  67752f:	cc                   	int3
  677530:	56                   	push   esi
  677531:	8b f1                	mov    esi,ecx
  677533:	e8 68 ce ff ff       	call   0x6743a0
  677538:	8b c6                	mov    eax,esi
  67753a:	5e                   	pop    esi
  67753b:	c3                   	ret
  67753c:	cc                   	int3
  67753d:	cc                   	int3
  67753e:	cc                   	int3
  67753f:	cc                   	int3
