
D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe:     file format pei-i386


Disassembly of section .text:

007c4b80 <.text+0x3c3b80>:
  7c4b80:	55                   	push   %ebp
  7c4b81:	8b ec                	mov    %esp,%ebp
  7c4b83:	83 ec 20             	sub    $0x20,%esp
  7c4b86:	83 e4 f0             	and    $0xfffffff0,%esp
  7c4b89:	d9 c0                	fld    %st(0)
  7c4b8b:	d9 54 24 18          	fsts   0x18(%esp)
  7c4b8f:	df 7c 24 10          	fistpll 0x10(%esp)
  7c4b93:	df 6c 24 10          	fildll 0x10(%esp)
  7c4b97:	8b 54 24 18          	mov    0x18(%esp),%edx
  7c4b9b:	8b 44 24 10          	mov    0x10(%esp),%eax
  7c4b9f:	85 c0                	test   %eax,%eax
  7c4ba1:	74 3c                	je     0x7c4bdf
  7c4ba3:	de e9                	fsubrp %st,%st(1)
  7c4ba5:	85 d2                	test   %edx,%edx
  7c4ba7:	79 1e                	jns    0x7c4bc7
  7c4ba9:	d9 1c 24             	fstps  (%esp)
  7c4bac:	8b 0c 24             	mov    (%esp),%ecx
  7c4baf:	81 f1 00 00 00 80    	xor    $0x80000000,%ecx
  7c4bb5:	81 c1 ff ff ff 7f    	add    $0x7fffffff,%ecx
  7c4bbb:	83 d0 00             	adc    $0x0,%eax
  7c4bbe:	8b 54 24 14          	mov    0x14(%esp),%edx
  7c4bc2:	83 d2 00             	adc    $0x0,%edx
  7c4bc5:	eb 2c                	jmp    0x7c4bf3
  7c4bc7:	d9 1c 24             	fstps  (%esp)
  7c4bca:	8b 0c 24             	mov    (%esp),%ecx
  7c4bcd:	81 c1 ff ff ff 7f    	add    $0x7fffffff,%ecx
  7c4bd3:	83 d8 00             	sbb    $0x0,%eax
  7c4bd6:	8b 54 24 14          	mov    0x14(%esp),%edx
  7c4bda:	83 da 00             	sbb    $0x0,%edx
  7c4bdd:	eb 14                	jmp    0x7c4bf3
  7c4bdf:	8b 54 24 14          	mov    0x14(%esp),%edx
  7c4be3:	f7 c2 ff ff ff 7f    	test   $0x7fffffff,%edx
  7c4be9:	75 b8                	jne    0x7c4ba3
  7c4beb:	d9 5c 24 18          	fstps  0x18(%esp)
  7c4bef:	d9 5c 24 18          	fstps  0x18(%esp)
  7c4bf3:	c9                   	leave
  7c4bf4:	c3                   	ret
  7c4bf5:	cc                   	int3
  7c4bf6:	cc                   	int3
  7c4bf7:	cc                   	int3
  7c4bf8:	cc                   	int3
  7c4bf9:	cc                   	int3
  7c4bfa:	cc                   	int3
  7c4bfb:	cc                   	int3
  7c4bfc:	cc                   	int3
  7c4bfd:	cc                   	int3
  7c4bfe:	cc                   	int3
  7c4bff:	cc                   	int3
  7c4c00:	55                   	push   %ebp
  7c4c01:	8b ec                	mov    %esp,%ebp
  7c4c03:	51                   	push   %ecx
  7c4c04:	53                   	push   %ebx
  7c4c05:	8b 45 0c             	mov    0xc(%ebp),%eax
  7c4c08:	83 c0 0c             	add    $0xc,%eax
  7c4c0b:	89 45 fc             	mov    %eax,-0x4(%ebp)
  7c4c0e:	64                   	fs
  7c4c0f:	8b                   	.byte 0x8b
