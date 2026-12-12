# Checkerboard mask
#	<in.H Checker > out.H
#%
integer n1, n2, n3
from history:	integer n1, n2, n3=1
allocate:	real  data(n1,n2)

subroutine doit( n1,n2, n3, data)
integer i1,i2,i3, n1,n2, n3
real	data(n1,n2), d1,d2,    phi, xpt, tim, atan2
from history:	real	d1, d2
call hclose()
do i3=1, n3 {
	call sreed( 'in',  data, n1*n2*4)
	do i1=2,n1 { tim = (i1-1)*d1 
	do i2=1,n2 { xpt = abs((i2-1)*d2 - n2*d2/2)
		phi = atan2( xpt, tim)
#		data(i1,i2) = cos(60*phi)**2 * data(i1,i2)
#		data(i1,i2) = cos(30*phi)**2 * data(i1,i2)
#		data(i1,i2) = cos(15*phi)**6 * data(i1,i2)
		data(i1,i2) = cos(40*phi)**6 * data(i1,i2)
		}}
	call srite( 'out',  data, n1*n2*4)
	}
return; end

