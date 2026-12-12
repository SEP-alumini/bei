#	Here are my planned labels
#	
#	1  in1
#	2  C in1
#	3  C' in1
#	4  in2	(a doublet)
#	5  C  in2
#	6  C' in2
#	7  C C in1
#	
# make a figure illustrating causint
#%
integer n1,n2
from par:	integer n1=30, n2=7
allocate:	real  datr(n1,n2)

subroutine doit(datr,n1,n2)
integer              n1,n2,  i1,i2
real            datr(n1,n2)
call zero(n1*n2, datr)
datr(n1/2,1) = 1.

call causint( 0, 0, n1, datr(1,1),  datr(1,2) )
call causint( 1, 0, n1, datr(1,3),  datr(1,1) )

datr(n1/3,4) = 1.
datr(n1/2,4) = -1.

call causint( 0, 0, n1, datr(1,4),  datr(1,5) )
call causint( 1, 0, n1, datr(1,6),  datr(1,4) )
call causint( 0, 0, n1, datr(1,5),  datr(1,7) )

call hclose()

call srite('out', datr, n1*n2*4)
return; end


