# make oversampled synthetic
# nearest neighbor interpolation.
#
# < in.H Oversamp vel=1.5 n2=500 > out.H
#
#%
integer n1, n2
from history:	integer n1
from either:	integer n2 
to history: integer n2
allocate:	real data(n1,n2), modl(n1)

subroutine doit( n1,n2, modl, data)
integer i1,i2,n1,n2, j2, it
real vel, o1,d1,o2,d2, x,z,t
real  modl(n1), data(n1,n2)
from history:	real o1,d1, o2, d2
from par:	real vel=1.5
from par:	integer j2
d2 = d2/j2
to history:	real d2
call hclose()

call sreed( 'in',  modl, n1*4)
call zero( n1*n2, data)
do i2=1,n2 { x = o2 +(i2-1)*d2
do i1=1,n1 { z = o1 +(i1-1)*d1
	t = sqrt( z*z + (x/vel)**2 )
#	it = 1.5 + (t-o1)/d1
#	if( it < n1)
#		data(it,i2) = data(it,i2) + modl(i1)
	call spot1( 0, 1, n1, o1, d1, t, modl(i1), data(1,i2) )
	}}
call srite( 'out', data, n1*n2*4)
return; end

#subroutine spot1( conj, add, nt,t0,dt, t, val, vec)
