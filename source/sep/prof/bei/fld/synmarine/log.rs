#% Synthetic marine data tape movie generation
integer nt, nh, ny, nz
from par:	integer nt=250, nh=48, ny=10, nz=25
allocate:	real data(nt,nh,ny)

subroutine doit( nt,nh,ny, data, nz)
integer	esize, nt, nh, ny, nz
          real	data(nt,nh,ny), rand01, x
esize=4
#call srite( 'out', data, 4*nt*nh*ny )

a = alog(10.)/alog(2.)
call putch('a','f',a)
call hclose()


return; end 

