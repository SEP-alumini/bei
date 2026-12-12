# Synthetic marine data tape movie generation
#%
integer nt, nh, ny, nz
from param:	integer nt=250, nh=48, ny=10, nz=25

allocate:	real data(nt,nh,ny)

subroutine doit( nt,nh,ny, data, nz)
integer	esize, nt, nh, ny, nz
          real	data(nt,nh,ny), rand01
esize=4
to history:	integer esize, n1:nt, n2:nh, n3:ny
call hclose()
call synmarine1 (   data,   nt,nh,ny, nz)
call srite( 'out', data, 4*nt*nh*ny )
return; end 

