# <in.H  NmoMovie vel=1.48 n3=7  > out.H
#
# keyword NmoMovie
# JFC and Carol King
#%
integer n1, n2, esize
from history:	integer n1, n2, esize
if (esize !=4)	call erexit('esize != 4')
allocate:	real  tt(n1,n2), zz(n1,n2), slow(n1)

subroutine dumb( n1,n2, slow, tt, zz)
integer	i1,i2, n1,n2, i3, n3
real	slow(n1), tt(n1,n2), zz(n1,n2), vel, x, o1,d1,o2,d2
from history:	real	o1,d1,o2,d2
from par:	real	vel=1.44
from par:	integer n3=7
call sreed('in', tt, 4*n1*n2)
call hclose()	# no more putch
do i3= 1, n3 {
	do i1= 1, n1
		slow(i1) = (1./vel) * sqrt((i3-1.) / ( n3-1.))
	do i2= 1, n2 {
		x = o2 + d2 * (i2-1)
#		call nmo1( 0, 0, slow, x, o1, d1, n1, tt(1,i2), zz(1,i2) )
		call nmo1( 1, 0, slow, x, o1, d1, n1, zz(1,i2), tt(1,i2) )
		}
	call srite( 'out', zz, 4*n1*n2) 
	}
return;	end

