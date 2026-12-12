#
#% Wave field extrapolation program in omega, x ,z
#
# subroutinized for Jon's IEI
# Martin Karrenbach 5-1-91

integer nt,nx,nz,nw,esize
real    v,dx,dz,lambda

from par:       integer nz:nz=96, nx:nx=48, nt:nt=12, nw:nw=2
from par:       real v:v=1., dz:dz=1., dx:dx=2
from par:       real lambda:lambda=nz*dz/4 
to history:	integer n1:nz, n2:nx, n3:nt, esize=4

allocate:       real ppp(nz,nx,nt)	

subroutine test(nz,nx,nt,nw,dz,dx,lambda,v,ppp)
integer nz,nx,nt,nw
real dz,dx,lambda,v,ppp(nz,nx,nt)
call hclose()

call wavemovie(nz,nx,nt,nw,dz,dx,lambda,v,ppp)

call srite('out', ppp, nt*nx*nz*4)
call exit(0);
return; end



