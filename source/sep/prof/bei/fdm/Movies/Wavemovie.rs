#	Finite Difference wave movie
#%
integer nt,nx,nz, nw, nlam
real dx,dz,v
from par: integer n3:nt=12, n2:nx=48, n1:nz=96,  nw=4, nlam=4
from par:	real dx=2, dz=1, v=1
allocate: real p(nz,nx,nt)
allocate: complex cd(nx), q(nx)

subroutine doit( nt, nx, nz, nw, nlam, dx,dz,v, p, cd, q)
integer          nt, nx, nz, nw, nlam 
real				       dx,dz,v, p(nz,nx,nt)
complex						   cd(nx), q(nx)
call wavemovie(  nt, nx, nz, nw, nlam, dx,dz,v, p, cd, q)
call srite( 'out', p, nz*nx*nt*4)
call hclose()
return; end


