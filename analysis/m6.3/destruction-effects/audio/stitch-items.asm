
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

004cf520 <.text+0xce520>:
  4cf520:	83 ec 08             	sub    $0x8,%esp
  4cf523:	8b 44 24 0c          	mov    0xc(%esp),%eax
  4cf527:	53                   	push   %ebx
  4cf528:	55                   	push   %ebp
  4cf529:	56                   	push   %esi
  4cf52a:	57                   	push   %edi
  4cf52b:	8b f9                	mov    %ecx,%edi
  4cf52d:	8b 4f 1c             	mov    0x1c(%edi),%ecx
  4cf530:	0f be 51 08          	movsbl 0x8(%ecx),%edx
  4cf534:	33 ed                	xor    %ebp,%ebp
  4cf536:	3b c5                	cmp    %ebp,%eax
  4cf538:	89 54 24 10          	mov    %edx,0x10(%esp)
  4cf53c:	74 34                	je     0x4cf572
  4cf53e:	8b 18                	mov    (%eax),%ebx
  4cf540:	8d 77 04             	lea    0x4(%edi),%esi
  4cf543:	89 1e                	mov    %ebx,(%esi)
  4cf545:	8b 58 04             	mov    0x4(%eax),%ebx
  4cf548:	89 5e 04             	mov    %ebx,0x4(%esi)
  4cf54b:	8b 58 08             	mov    0x8(%eax),%ebx
  4cf54e:	89 5e 08             	mov    %ebx,0x8(%esi)
  4cf551:	8b 58 0c             	mov    0xc(%eax),%ebx
  4cf554:	89 5e 0c             	mov    %ebx,0xc(%esi)
  4cf557:	8b 58 10             	mov    0x10(%eax),%ebx
  4cf55a:	89 5e 10             	mov    %ebx,0x10(%esi)
  4cf55d:	8b 40 14             	mov    0x14(%eax),%eax
  4cf560:	89 46 14             	mov    %eax,0x14(%esi)
  4cf563:	8b 47 08             	mov    0x8(%edi),%eax
  4cf566:	69 c0 ff 7f 00 00    	imul   $0x7fff,%eax,%eax
  4cf56c:	c1 f8 0f             	sar    $0xf,%eax
  4cf56f:	89 47 08             	mov    %eax,0x8(%edi)
  4cf572:	8a 41 09             	mov    0x9(%ecx),%al
  4cf575:	84 c0                	test   %al,%al
  4cf577:	89 6c 24 14          	mov    %ebp,0x14(%esp)
  4cf57b:	0f 86 c4 00 00 00    	jbe    0x4cf645
  4cf581:	89 6c 24 1c          	mov    %ebp,0x1c(%esp)
  4cf585:	8d 5f 24             	lea    0x24(%edi),%ebx
  4cf588:	eb 06                	jmp    0x4cf590
  4cf58a:	8d 9b 00 00 00 00    	lea    0x0(%ebx),%ebx
  4cf590:	8b 0d c4 20 91 00    	mov    0x9120c4,%ecx
  4cf596:	3b cd                	cmp    %ebp,%ecx
  4cf598:	74 2e                	je     0x4cf5c8
  4cf59a:	8b 51 18             	mov    0x18(%ecx),%edx
  4cf59d:	3b 51 2c             	cmp    0x2c(%ecx),%edx
  4cf5a0:	74 26                	je     0x4cf5c8
  4cf5a2:	55                   	push   %ebp
  4cf5a3:	6a 01                	push   $0x1
  4cf5a5:	e8 26 6a f9 ff       	call   0x465fd0
  4cf5aa:	3b c5                	cmp    %ebp,%eax
  4cf5ac:	74 1a                	je     0x4cf5c8
  4cf5ae:	8b 4f 1c             	mov    0x1c(%edi),%ecx
  4cf5b1:	8b 51 10             	mov    0x10(%ecx),%edx
  4cf5b4:	03 54 24 1c          	add    0x1c(%esp),%edx
  4cf5b8:	89 50 04             	mov    %edx,0x4(%eax)
  4cf5bb:	89 28                	mov    %ebp,(%eax)
  4cf5bd:	89 68 0c             	mov    %ebp,0xc(%eax)
  4cf5c0:	89 68 08             	mov    %ebp,0x8(%eax)
  4cf5c3:	89 68 10             	mov    %ebp,0x10(%eax)
  4cf5c6:	eb 02                	jmp    0x4cf5ca
  4cf5c8:	33 c0                	xor    %eax,%eax
  4cf5ca:	3b c5                	cmp    %ebp,%eax
  4cf5cc:	89 03                	mov    %eax,(%ebx)
  4cf5ce:	74 4b                	je     0x4cf61b
  4cf5d0:	c7 00 01 00 00 00    	movl   $0x1,(%eax)
  4cf5d6:	8b 47 1c             	mov    0x1c(%edi),%eax
  4cf5d9:	0f be 70 08          	movsbl 0x8(%eax),%esi
  4cf5dd:	8b 2b                	mov    (%ebx),%ebp
  4cf5df:	69 f6 68 01 00 00    	imul   $0x168,%esi,%esi
  4cf5e5:	81 c6 e0 23 91 00    	add    $0x9123e0,%esi
  4cf5eb:	8b 46 0c             	mov    0xc(%esi),%eax
  4cf5ee:	3b 46 08             	cmp    0x8(%esi),%eax
  4cf5f1:	72 11                	jb     0x4cf604
  4cf5f3:	8b 16                	mov    (%esi),%edx
  4cf5f5:	40                   	inc    %eax
  4cf5f6:	50                   	push   %eax
  4cf5f7:	8b ce                	mov    %esi,%ecx
  4cf5f9:	ff 52 0c             	call   *0xc(%edx)
  4cf5fc:	50                   	push   %eax
  4cf5fd:	8b ce                	mov    %esi,%ecx
  4cf5ff:	e8 cc 0b ff ff       	call   0x4c01d0
  4cf604:	8b 46 0c             	mov    0xc(%esi),%eax
  4cf607:	8b 4e 04             	mov    0x4(%esi),%ecx
  4cf60a:	8d 04 c1             	lea    (%ecx,%eax,8),%eax
  4cf60d:	85 c0                	test   %eax,%eax
  4cf60f:	74 05                	je     0x4cf616
  4cf611:	89 28                	mov    %ebp,(%eax)
  4cf613:	89 78 04             	mov    %edi,0x4(%eax)
  4cf616:	ff 46 0c             	incl   0xc(%esi)
  4cf619:	33 ed                	xor    %ebp,%ebp
  4cf61b:	8b 57 1c             	mov    0x1c(%edi),%edx
  4cf61e:	8b 44 24 14          	mov    0x14(%esp),%eax
  4cf622:	8b 74 24 1c          	mov    0x1c(%esp),%esi
  4cf626:	0f b6 4a 09          	movzbl 0x9(%edx),%ecx
  4cf62a:	40                   	inc    %eax
  4cf62b:	83 c6 10             	add    $0x10,%esi
  4cf62e:	83 c3 04             	add    $0x4,%ebx
  4cf631:	3b c1                	cmp    %ecx,%eax
  4cf633:	89 44 24 14          	mov    %eax,0x14(%esp)
  4cf637:	89 74 24 1c          	mov    %esi,0x1c(%esp)
  4cf63b:	0f 8c 4f ff ff ff    	jl     0x4cf590
  4cf641:	8b 54 24 10          	mov    0x10(%esp),%edx
  4cf645:	8b c2                	mov    %edx,%eax
  4cf647:	6b d2 74             	imul   $0x74,%edx,%edx
  4cf64a:	69 c0 68 01 00 00    	imul   $0x168,%eax,%eax
  4cf650:	c6 47 20 01          	movb   $0x1,0x20(%edi)
  4cf654:	8b 88 ec 23 91 00    	mov    0x9123ec(%eax),%ecx
  4cf65a:	8b 92 5c 3c 91 00    	mov    0x913c5c(%edx),%edx
  4cf660:	8d 74 11 e7          	lea    -0x19(%ecx,%edx,1),%esi
  4cf664:	3b f5                	cmp    %ebp,%esi
  4cf666:	7e 31                	jle    0x4cf699
  4cf668:	33 ff                	xor    %edi,%edi
  4cf66a:	8d 9b 00 00 00 00    	lea    0x0(%ebx),%ebx
  4cf670:	8b 44 24 10          	mov    0x10(%esp),%eax
  4cf674:	56                   	push   %esi
  4cf675:	57                   	push   %edi
  4cf676:	50                   	push   %eax
  4cf677:	e8 04 f5 ff ff       	call   0x4ceb80
  4cf67c:	8b 4c 24 1c          	mov    0x1c(%esp),%ecx
  4cf680:	2b f0                	sub    %eax,%esi
  4cf682:	56                   	push   %esi
  4cf683:	57                   	push   %edi
  4cf684:	51                   	push   %ecx
  4cf685:	e8 56 f6 ff ff       	call   0x4cece0
  4cf68a:	83 c4 18             	add    $0x18,%esp
  4cf68d:	2b f0                	sub    %eax,%esi
  4cf68f:	74 08                	je     0x4cf699
  4cf691:	83 ff 0a             	cmp    $0xa,%edi
  4cf694:	74 03                	je     0x4cf699
  4cf696:	47                   	inc    %edi
  4cf697:	eb d7                	jmp    0x4cf670
  4cf699:	5f                   	pop    %edi
  4cf69a:	5e                   	pop    %esi
  4cf69b:	5d                   	pop    %ebp
  4cf69c:	5b                   	pop    %ebx
  4cf69d:	83 c4 08             	add    $0x8,%esp
  4cf6a0:	c2 04 00             	ret    $0x4
  4cf6a3:	cc                   	int3
  4cf6a4:	cc                   	int3
  4cf6a5:	cc                   	int3
  4cf6a6:	cc                   	int3
  4cf6a7:	cc                   	int3
  4cf6a8:	cc                   	int3
  4cf6a9:	cc                   	int3
  4cf6aa:	cc                   	int3
  4cf6ab:	cc                   	int3
  4cf6ac:	cc                   	int3
  4cf6ad:	cc                   	int3
  4cf6ae:	cc                   	int3
  4cf6af:	cc                   	int3
  4cf6b0:	83 ec 08             	sub    $0x8,%esp
  4cf6b3:	8b 44 24 0c          	mov    0xc(%esp),%eax
  4cf6b7:	56                   	push   %esi
  4cf6b8:	8b f1                	mov    %ecx,%esi
  4cf6ba:	8b 4c 24 14          	mov    0x14(%esp),%ecx
  4cf6be:	6a 00                	push   $0x0
  4cf6c0:	89 44 24 08          	mov    %eax,0x8(%esp)
  4cf6c4:	8b 46 08             	mov    0x8(%esi),%eax
  4cf6c7:	8d 54 24 08          	lea    0x8(%esp),%edx
  4cf6cb:	52                   	push   %edx
  4cf6cc:	50                   	push   %eax
  4cf6cd:	89 4c 24 14          	mov    %ecx,0x14(%esp)
  4cf6d1:	8b 4e 04             	mov    0x4(%esi),%ecx
  4cf6d4:	51                   	push   %ecx
  4cf6d5:	8d 44 24 20          	lea    0x20(%esp),%eax
  4cf6d9:	50                   	push   %eax
  4cf6da:	e8 61 a2 ff ff       	call   0x4c9940
  4cf6df:	8b 54 24 24          	mov    0x24(%esp),%edx
  4cf6e3:	83 c4 14             	add    $0x14,%esp
  4cf6e6:	8d 4c 24 04          	lea    0x4(%esp),%ecx
  4cf6ea:	51                   	push   %ecx
  4cf6eb:	6a 01                	push   $0x1
  4cf6ed:	52                   	push   %edx
  4cf6ee:	8b ce                	mov    %esi,%ecx
  4cf6f0:	e8 2b e2 ff ff       	call   0x4cd920
  4cf6f5:	5e                   	pop    %esi
  4cf6f6:	83 c4 08             	add    $0x8,%esp
  4cf6f9:	c2 08 00             	ret    $0x8
  4cf6fc:	cc                   	int3
  4cf6fd:	cc                   	int3
  4cf6fe:	cc                   	int3
  4cf6ff:	cc                   	int3
