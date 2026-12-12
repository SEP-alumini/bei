#% Slicing Pie dipfilter

integer nt,nx

from history:	integer n1:nt, n2:nx

allocate: complex data(nt,nx)

subroutine doit(nt,nx, data)
integer 	nt,nx
complex 	       data(nt,nx)
real 		velocity
integer 	iw,ikx				# these variables are to use
real 		dt,dx, w0,dw,w, kx0,dkx,kx, pi  # these variables are to use
#						^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
from history:	real d1:dt, d2:dx
from par: 	real velocity=1500.

to history:     integer n1:nt, n2:nx

call hclose();

call sreed('in', data, nt*nx*8)

velocity = velocity/10 				# velocity unit ( km/sec )

call ft1axis( 0,  1., nt,nx, data)
call ft2axis( 0, -1., nt,nx, data)
#-------------------------------------------------------------------
#	Your dip filter will be here
#-------------------------------------------------------------------
pi = 4.*atan(1.);       w0  = -pi/dt;   dw  = 2.*pi/(nt*dt)
                        kx0 = -pi/dx;   dkx = 2.*pi/(nx*dx)

do ikx = 1, nx { kx = kx0 + (ikx-1) * dkx
do iw  = 1, nt { w  = w0  + (iw -1) * dw
		 if( abs(w) <= abs(kx*velocity) )
		 	data(iw,ikx) = cmplx(0.,0.)
		}}
#-------------------------------------------------------------------

call ft1axis( 1,  1., nt,nx, data)
call ft2axis( 1, -1., nt,nx, data)

call srite('out', data, nt*nx*8)	 	# print out filtered data


return; end
