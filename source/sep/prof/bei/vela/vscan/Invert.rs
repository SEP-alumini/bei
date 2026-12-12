# <in.H  Invert  > out.H
#
#	out = 1./in
#%
integer n1, n2, n3, esize
from history:	integer n1, n2, n3, esize
if (esize !=4)	call erexit('esize != 4')
allocate:	real data(n1,n2)

subroutine dumb( n1,n2, data)
integer	i1,i2, n1,n2
real	data(n1,n2)
call putch('title','s',' ')
call hclose()	# no more putch
call sreed(  'in', data, 4*n1*n2)
do i1=1,n1
	do i2=1,n2
		if( data(i1,i2) != 0.0 )
			data(i1,i2) = 1./ data(i1,i2)
call srite( 'out', data, 4*n1*n2) 
return;	end
