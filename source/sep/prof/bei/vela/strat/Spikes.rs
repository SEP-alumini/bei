# Spikes n1=100  > out.H
#
#%
integer n1, esize
from par:	integer n1=100, esize=4
if (esize !=4)	call erexit('esize != 4')
allocate:	real x(n1)

	subroutine dumb( n1, x)
	integer	i1, n1
	real	x(n1)
	call hclose()	# no more putch
	do i1=1,n1
		 x(i1) = 0.
	x(int(.1*n1)) = 1.
	x(int(.2*n1)) = -1.
	x(int(.3*n1)) = 1.
	x(int(.4*n1)) = -1.
#	x(int(.5*n1)) = 1.
	x(int(.6*n1)) = -1.
	x(int(.7*n1)) = 1.
	x(int(.8*n1))= -1.
	x(int(.9*n1)) = 1.
	call srite( 'out', x, 4*n1)
	return
	end
