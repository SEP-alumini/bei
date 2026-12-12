# Synthetic marine data tape movie generation
#% 
integer nt, nh, ny, nz
from par:	integer nt=250, nh=48, ny=10, nz=25
allocate:	real data(nt,nh,ny)

subroutine doit( nt,nh,ny, data, nz)
integer	 esize,  nt,nh,ny, 	 nz
real			   data(nt,nh,ny), maxamp,maxdelay
from param:	real maxamp=2., maxdelay=5.
esize=4
to history:	integer esize, n1:nt, n2:nh, n3:ny
call hclose()
maxamp = maxamp/10.
call syncmp (   data,   nt,nh,ny, nz, maxamp, maxdelay)
call srite( 'out', data, 4*nt*nh*ny )
return; end 
