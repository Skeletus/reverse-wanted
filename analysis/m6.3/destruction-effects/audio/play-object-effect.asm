
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

0063aa10 <.text+0x239a10>:
  63aa10:	6a ff                	push   $0xffffffff
  63aa12:	68 db 93 87 00       	push   $0x8793db
  63aa17:	64 a1 00 00 00 00    	mov    %fs:0x0,%eax
  63aa1d:	50                   	push   %eax
  63aa1e:	64 89 25 00 00 00 00 	mov    %esp,%fs:0x0
  63aa25:	81 ec c4 00 00 00    	sub    $0xc4,%esp
  63aa2b:	53                   	push   %ebx
  63aa2c:	55                   	push   %ebp
  63aa2d:	8b e9                	mov    %ecx,%ebp
  63aa2f:	56                   	push   %esi
  63aa30:	57                   	push   %edi
  63aa31:	89 6c 24 50          	mov    %ebp,0x50(%esp)
  63aa35:	c7 45 00 a8 71 8a 00 	movl   $0x8a71a8,0x0(%ebp)
  63aa3c:	8b 45 08             	mov    0x8(%ebp),%eax
  63aa3f:	85 c0                	test   %eax,%eax
  63aa41:	c7 84 24 dc 00 00 00 	movl   $0x0,0xdc(%esp)
  63aa48:	00 00 00 00 
  63aa4c:	0f 84 82 02 00 00    	je     0x63acd4
  63aa52:	50                   	push   %eax
  63aa53:	e8 e8 9b e1 ff       	call   0x454640
  63aa58:	50                   	push   %eax
  63aa59:	68 4c e7 ce eb       	push   $0xebcee74c
  63aa5e:	e8 6d b5 e1 ff       	call   0x455fd0
  63aa63:	8b f8                	mov    %eax,%edi
  63aa65:	83 c4 0c             	add    $0xc,%esp
  63aa68:	85 ff                	test   %edi,%edi
  63aa6a:	89 7c 24 20          	mov    %edi,0x20(%esp)
  63aa6e:	0f 84 60 02 00 00    	je     0x63acd4
  63aa74:	8b 45 20             	mov    0x20(%ebp),%eax
  63aa77:	85 c0                	test   %eax,%eax
  63aa79:	0f 84 55 02 00 00    	je     0x63acd4
  63aa7f:	8b 0d 1c 05 93 00    	mov    0x93051c,%ecx
  63aa85:	50                   	push   %eax
  63aa86:	a1 14 05 93 00       	mov    0x930514,%eax
  63aa8b:	8d 14 c8             	lea    (%eax,%ecx,8),%edx
  63aa8e:	52                   	push   %edx
  63aa8f:	50                   	push   %eax
  63aa90:	e8 5b a7 f9 ff       	call   0x5d51f0
  63aa95:	83 c4 0c             	add    $0xc,%esp
  63aa98:	85 c0                	test   %eax,%eax
  63aa9a:	0f 84 34 02 00 00    	je     0x63acd4
  63aaa0:	8b 58 04             	mov    0x4(%eax),%ebx
  63aaa3:	85 db                	test   %ebx,%ebx
  63aaa5:	0f 84 29 02 00 00    	je     0x63acd4
  63aaab:	8b 45 1c             	mov    0x1c(%ebp),%eax
  63aaae:	85 c0                	test   %eax,%eax
  63aab0:	75 0f                	jne    0x63aac1
  63aab2:	8b 03                	mov    (%ebx),%eax
  63aab4:	8b cb                	mov    %ebx,%ecx
  63aab6:	ff 50 24             	call   *0x24(%eax)
  63aab9:	84 c0                	test   %al,%al
  63aabb:	0f 85 13 02 00 00    	jne    0x63acd4
  63aac1:	8b 4d 10             	mov    0x10(%ebp),%ecx
  63aac4:	68 00 00 80 3f       	push   $0x3f800000
  63aac9:	6a 00                	push   $0x0
  63aacb:	51                   	push   %ecx
  63aacc:	e8 9f 72 dc ff       	call   0x401d70
  63aad1:	d9 5c 24 30          	fstps  0x30(%esp)
  63aad5:	8b 13                	mov    (%ebx),%edx
  63aad7:	83 c4 0c             	add    $0xc,%esp
  63aada:	8d 44 24 54          	lea    0x54(%esp),%eax
  63aade:	50                   	push   %eax
  63aadf:	8b cb                	mov    %ebx,%ecx
  63aae1:	ff 52 3c             	call   *0x3c(%edx)
  63aae4:	8b 4c 24 24          	mov    0x24(%esp),%ecx
  63aae8:	8b c1                	mov    %ecx,%eax
  63aaea:	89 4c 24 38          	mov    %ecx,0x38(%esp)
  63aaee:	c7 44 24 3c 00 00 00 	movl   $0x0,0x3c(%esp)
  63aaf5:	00 
  63aaf6:	8b 4c 24 3c          	mov    0x3c(%esp),%ecx
  63aafa:	89 44 24 18          	mov    %eax,0x18(%esp)
  63aafe:	8b 84 24 88 00 00 00 	mov    0x88(%esp),%eax
  63ab05:	89 4c 24 1c          	mov    %ecx,0x1c(%esp)
  63ab09:	8b 8c 24 8c 00 00 00 	mov    0x8c(%esp),%ecx
  63ab10:	c7 44 24 34 00 00 00 	movl   $0x0,0x34(%esp)
  63ab17:	00 
  63ab18:	8b 54 24 34          	mov    0x34(%esp),%edx
  63ab1c:	89 44 24 2c          	mov    %eax,0x2c(%esp)
  63ab20:	8b 45 0c             	mov    0xc(%ebp),%eax
  63ab23:	89 4c 24 30          	mov    %ecx,0x30(%esp)
  63ab27:	3b 05 bc dd 91 00    	cmp    0x91ddbc,%eax
  63ab2d:	89 54 24 14          	mov    %edx,0x14(%esp)
  63ab31:	8b 94 24 84 00 00 00 	mov    0x84(%esp),%edx
  63ab38:	89 54 24 28          	mov    %edx,0x28(%esp)
  63ab3c:	0f 84 d9 00 00 00    	je     0x63ac1b
  63ab42:	8b 13                	mov    (%ebx),%edx
  63ab44:	8b cb                	mov    %ebx,%ecx
  63ab46:	ff 52 40             	call   *0x40(%edx)
  63ab49:	85 c0                	test   %eax,%eax
  63ab4b:	0f                   	.byte 0xf
  63ab4c:	84                   	.byte 0x84
  63ab4d:	83 01 00             	addl   $0x0,(%ecx)
