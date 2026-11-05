
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

004c7400 <.text+0xc6400>:
  4c7400:	ff 83 c4 30 5f 5e    	incl   0x5e5f30c4(%ebx)
  4c7406:	5b                   	pop    %ebx
  4c7407:	5d                   	pop    %ebp
  4c7408:	c3                   	ret
  4c7409:	8b 54 24 0c          	mov    0xc(%esp),%edx
  4c740d:	55                   	push   %ebp
  4c740e:	52                   	push   %edx
  4c740f:	51                   	push   %ecx
  4c7410:	e8 bb a6 ff ff       	call   0x4c1ad0
  4c7415:	83 c4 0c             	add    $0xc,%esp
  4c7418:	5d                   	pop    %ebp
  4c7419:	c3                   	ret
  4c741a:	cc                   	int3
  4c741b:	cc                   	int3
  4c741c:	cc                   	int3
  4c741d:	cc                   	int3
  4c741e:	cc                   	int3
  4c741f:	cc                   	int3
  4c7420:	8b 54 24 08          	mov    0x8(%esp),%edx
  4c7424:	8b 4c 24 04          	mov    0x4(%esp),%ecx
  4c7428:	56                   	push   %esi
  4c7429:	8b 74 24 10          	mov    0x10(%esp),%esi
  4c742d:	8d 44 12 02          	lea    0x2(%edx,%edx,1),%eax
  4c7431:	3b c6                	cmp    %esi,%eax
  4c7433:	57                   	push   %edi
  4c7434:	8b fa                	mov    %edx,%edi
  4c7436:	7d 2b                	jge    0x4c7463
  4c7438:	53                   	push   %ebx
  4c7439:	8d a4 24 00 00 00 00 	lea    0x0(%esp),%esp
  4c7440:	8b 1c c1             	mov    (%ecx,%eax,8),%ebx
  4c7443:	3b 5c c1 f8          	cmp    -0x8(%ecx,%eax,8),%ebx
  4c7447:	73 01                	jae    0x4c744a
  4c7449:	48                   	dec    %eax
  4c744a:	8b 1c c1             	mov    (%ecx,%eax,8),%ebx
  4c744d:	89 1c d1             	mov    %ebx,(%ecx,%edx,8)
  4c7450:	8b 5c c1 04          	mov    0x4(%ecx,%eax,8),%ebx
  4c7454:	89 5c d1 04          	mov    %ebx,0x4(%ecx,%edx,8)
  4c7458:	8b d0                	mov    %eax,%edx
  4c745a:	8d 44 00 02          	lea    0x2(%eax,%eax,1),%eax
  4c745e:	3b c6                	cmp    %esi,%eax
  4c7460:	7c de                	jl     0x4c7440
  4c7462:	5b                   	pop    %ebx
  4c7463:	75 12                	jne    0x4c7477
  4c7465:	8b 44 f1 f8          	mov    -0x8(%ecx,%esi,8),%eax
  4c7469:	89 04 d1             	mov    %eax,(%ecx,%edx,8)
  4c746c:	8b 44 f1 fc          	mov    -0x4(%ecx,%esi,8),%eax
  4c7470:	89 44 d1 04          	mov    %eax,0x4(%ecx,%edx,8)
  4c7474:	8d 56 ff             	lea    -0x1(%esi),%edx
  4c7477:	8b 44 24 1c          	mov    0x1c(%esp),%eax
  4c747b:	50                   	push   %eax
  4c747c:	8b 44 24 1c          	mov    0x1c(%esp),%eax
  4c7480:	50                   	push   %eax
  4c7481:	57                   	push   %edi
  4c7482:	52                   	push   %edx
  4c7483:	51                   	push   %ecx
  4c7484:	e8 a7 a6 ff ff       	call   0x4c1b30
  4c7489:	83 c4 14             	add    $0x14,%esp
  4c748c:	5f                   	pop    %edi
  4c748d:	5e                   	pop    %esi
  4c748e:	c3                   	ret
  4c748f:	cc                   	int3
  4c7490:	8b 44 24 0c          	mov    0xc(%esp),%eax
  4c7494:	8b 4c 24 08          	mov    0x8(%esp),%ecx
  4c7498:	8b 54 24 04          	mov    0x4(%esp),%edx
  4c749c:	6a 00                	push   $0x0
  4c749e:	6a 00                	push   $0x0
  4c74a0:	50                   	push   %eax
  4c74a1:	51                   	push   %ecx
  4c74a2:	52                   	push   %edx
  4c74a3:	e8 d8 a6 ff ff       	call   0x4c1b80
  4c74a8:	83 c4 14             	add    $0x14,%esp
  4c74ab:	c3                   	ret
  4c74ac:	cc                   	int3
  4c74ad:	cc                   	int3
  4c74ae:	cc                   	int3
  4c74af:	cc                   	int3
  4c74b0:	8b 44 24 04          	mov    0x4(%esp),%eax
  4c74b4:	8b 10                	mov    (%eax),%edx
  4c74b6:	8b 4c 24 0c          	mov    0xc(%esp),%ecx
  4c74ba:	89 11                	mov    %edx,(%ecx)
  4c74bc:	8b 50 04             	mov    0x4(%eax),%edx
  4c74bf:	89 51 04             	mov    %edx,0x4(%ecx)
  4c74c2:	8b 4c 24 14          	mov    0x14(%esp),%ecx
  4c74c6:	8b 54 24 10          	mov    0x10(%esp),%edx
  4c74ca:	51                   	push   %ecx
  4c74cb:	8b 4c 24 0c          	mov    0xc(%esp),%ecx
  4c74cf:	52                   	push   %edx
  4c74d0:	2b c8                	sub    %eax,%ecx
  4c74d2:	c1 f9 03             	sar    $0x3,%ecx
  4c74d5:	51                   	push   %ecx
  4c74d6:	6a 00                	push   $0x0
  4c74d8:	50                   	push   %eax
  4c74d9:	e8 42 ff ff ff       	call   0x4c7420
  4c74de:	83 c4 14             	add    $0x14,%esp
  4c74e1:	c3                   	ret
  4c74e2:	cc                   	int3
  4c74e3:	cc                   	int3
  4c74e4:	cc                   	int3
  4c74e5:	cc                   	int3
  4c74e6:	cc                   	int3
  4c74e7:	cc                   	int3
  4c74e8:	cc                   	int3
  4c74e9:	cc                   	int3
  4c74ea:	cc                   	int3
  4c74eb:	cc                   	int3
  4c74ec:	cc                   	int3
  4c74ed:	cc                   	int3
  4c74ee:	cc                   	int3
  4c74ef:	cc                   	int3
  4c74f0:	6a ff                	push   $0xffffffff
  4c74f2:	68 e4 bd 86 00       	push   $0x86bde4
  4c74f7:	64 a1 00 00 00 00    	mov    %fs:0x0,%eax
  4c74fd:	50                   	push   %eax
  4c74fe:	64 89 25 00 00 00 00 	mov    %esp,%fs:0x0
  4c7505:	51                   	push   %ecx
  4c7506:	a1 f8 86 8f 00       	mov    0x8f86f8,%eax
  4c750b:	85 c0                	test   %eax,%eax
  4c750d:	57                   	push   %edi
  4c750e:	8b f9                	mov    %ecx,%edi
  4c7510:	0f 84 b3 00 00 00    	je     0x4c75c9
  4c7516:	6a 00                	push   $0x0
  4c7518:	e8 33 45 20 00       	call   0x6cba50
  4c751d:	6a 30                	push   $0x30
  4c751f:	e8 ac b5 18 00       	call   0x652ad0
  4c7524:	83 c4 08             	add    $0x8,%esp
  4c7527:	89 44 24 04          	mov    %eax,0x4(%esp)
  4c752b:	85 c0                	test   %eax,%eax
  4c752d:	c7 44 24 10 00 00 00 	movl   $0x0,0x10(%esp)
  4c7534:	00 
  4c7535:	74 09                	je     0x4c7540
  4c7537:	8b c8                	mov    %eax,%ecx
  4c7539:	e8 a2 c2 ff ff       	call   0x4c37e0
  4c753e:	eb 02                	jmp    0x4c7542
  4c7540:	33 c0                	xor    %eax,%eax
  4c7542:	55                   	push   %ebp
  4c7543:	89 47 5c             	mov    %eax,0x5c(%edi)
  4c7546:	8b 10                	mov    (%eax),%edx
  4c7548:	83 cd ff             	or     $0xffffffff,%ebp
  4c754b:	56                   	push   %esi
  4c754c:	8b c8                	mov    %eax,%ecx
  4c754e:	89 6c 24 18          	mov    %ebp,0x18(%esp)
  4c7552:	ff 52 04             	call   *0x4(%edx)
  4c7555:	55                   	push   %ebp
  4c7556:	e8 d5 64 f9 ff       	call   0x45da30
  4c755b:	a3 e0 1f 91 00       	mov    %eax,0x911fe0
  4c7560:	a0 f8 1f 91 00       	mov    0x911ff8,%al
  4c7565:	83 c4 04             	add    $0x4,%esp
  4c7568:	84 c0                	test   %al,%al
  4c756a:	75 05                	jne    0x4c7571
  4c756c:	bd 01 00 00 00       	mov    $0x1,%ebp
  4c7571:	c6 05 f8 1f 91 00 00 	movb   $0x0,0x911ff8
  4c7578:	33 f6                	xor    %esi,%esi
  4c757a:	8d 9b 00 00 00 00    	lea    0x0(%ebx),%ebx
  4c7580:	3b f5                	cmp    %ebp,%esi
  4c7582:	74 16                	je     0x4c759a
  4c7584:	8b 04 b5 60 1f 91 00 	mov    0x911f60(,%esi,4),%eax
  4c758b:	85 c0                	test   %eax,%eax
  4c758d:	74 0b                	je     0x4c759a
  4c758f:	8b 57 70             	mov    0x70(%edi),%edx
  4c7592:	8b c8                	mov    %eax,%ecx
  4c7594:	8b 01                	mov    (%ecx),%eax
  4c7596:	52                   	push   %edx
  4c7597:	ff 50 08             	call   *0x8(%eax)
  4c759a:	46                   	inc    %esi
  4c759b:	83 fe 0d             	cmp    $0xd,%esi
  4c759e:	7c e0                	jl     0x4c7580
  4c75a0:	8b 0d b0 03 92 00    	mov    0x9203b0,%ecx
  4c75a6:	8b 09                	mov    (%ecx),%ecx
  4c75a8:	6a 00                	push   $0x0
  4c75aa:	6a 00                	push   $0x0
  4c75ac:	6a 01                	push   $0x1
  4c75ae:	6a 06                	push   $0x6
  4c75b0:	8d 87 a4 00 00 00    	lea    0xa4(%edi),%eax
  4c75b6:	50                   	push   %eax
  4c75b7:	68 92 09 d1 f2       	push   $0xf2d10992
  4c75bc:	e8 0f 08 18 00       	call   0x647dd0
  4c75c1:	5e                   	pop    %esi
  4c75c2:	89 87 a0 00 00 00    	mov    %eax,0xa0(%edi)
  4c75c8:	5d                   	pop    %ebp
  4c75c9:	8b 4c 24 08          	mov    0x8(%esp),%ecx
  4c75cd:	5f                   	pop    %edi
  4c75ce:	64 89 0d 00 00 00 00 	mov    %ecx,%fs:0x0
  4c75d5:	83 c4 10             	add    $0x10,%esp
  4c75d8:	c3                   	ret
  4c75d9:	cc                   	int3
  4c75da:	cc                   	int3
  4c75db:	cc                   	int3
  4c75dc:	cc                   	int3
  4c75dd:	cc                   	int3
  4c75de:	cc                   	int3
  4c75df:	cc                   	int3
  4c75e0:	56                   	push   %esi
  4c75e1:	c6 05 fa 1f 91 00 00 	movb   $0x0,0x911ffa
  4c75e8:	be 60 1f 91 00       	mov    $0x911f60,%esi
  4c75ed:	8d 49 00             	lea    0x0(%ecx),%ecx
  4c75f0:	8b 0e                	mov    (%esi),%ecx
  4c75f2:	85 c9                	test   %ecx,%ecx
  4c75f4:	74 05                	je     0x4c75fb
  4c75f6:	e8 75 1f 01 00       	call   0x4d9570
  4c75fb:	83 c6 04             	add    $0x4,%esi
  4c75fe:	81 fe 94 1f 91 00    	cmp    $0x911f94,%esi
  4c7604:	7c ea                	jl     0x4c75f0
  4c7606:	8b 0d a8 1f 91 00    	mov    0x911fa8,%ecx
  4c760c:	5e                   	pop    %esi
  4c760d:	e9                   	.byte 0xe9
  4c760e:	ee                   	out    %al,(%dx)
  4c760f:	aa                   	stos   %al,%es:(%edi)
