# Smooth with a rectangle.
#%
integer n1
from history:	integer n1
allocate:	real x(n1+n1)
subroutine doit( n1, x)
integer i1,i2,i3, n1,n2,n3, wide
real x(n1)
from history:	integer n1,n2,n3
from param:	integer wide=10
call hclose()
do i2=1,n2 {
do i3=1,n3 {
	call sreed( 'in', x, 4*n1)
	call boxconv( wide, n1, x, x)	# needs space n1+wide
	call srite( 'out', x, 4*n1)
	}}
return;	end
