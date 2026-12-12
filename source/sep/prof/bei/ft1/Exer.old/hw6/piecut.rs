#% Pie Slice dipfilter

integer nt,nx

from history:	integer n1:nt, n2:nx

allocate: complex data(nt,nx)

subroutine doit(nt,nx, data)
integer 	nt,nx
complex 	       data(nt,nx)
real 		velocity
#-------------------------------------------------------------------------------
integer 	iw,ikx				# these variables are to be used
real 		dt,dx, w0,dw,w, kx0,dkx,kx, pi  # these variables are to be used
#-------------------------------------------------------------------------------
from history:	real d1:dt, d2:dx
from par: 	real velocity=1500.
to history:     integer n1:nt, n2:nx

call hclose()

call sreed('in', data, nt*nx*8)

velocity = velocity/10 				# velocity unit ( km/sec )

call ft1axis( 0,  1., nt,nx, data)
call ft2axis( 0, -1., nt,nx, data)
#-------------------------------------------------------------------
#	Your dip filter will be here
#-------------------------------------------------------------------








#-------------------------------------------------------------------
call ft1axis( 1,  1., nt,nx, data)
call ft2axis( 1, -1., nt,nx, data)

call srite('out', data, nt*nx*8)	 	# print out filtered data


return; end
