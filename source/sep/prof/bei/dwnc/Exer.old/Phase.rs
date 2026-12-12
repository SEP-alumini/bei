# Phase Shift Migration and Diffraction
# < Hin Phase [v=]  [conj=0 ] > Hout
# conj=0	modeling and upward continuation
# conj=1	migration and downward continuation
# v=		constant velocity
# Keyword: phase-shift migration modeling
# Dimitri Bevc  	May 93	 Phase.rs
#%
integer nx,nt,nz,nt2,nx2,nz2, pad2,conj
real    dt,dx,dz

from par:	integer conj=0 
if(conj==0){
	from history: integer n1:nz, n2:nx
	from history: real d1:dz,d2:dx
	from par:     integer nt
	from par:     real    dt
}
else{
	from history:	integer n1:nt, n2:nx
	from history:	real d1:dt,d2:dx
	from par:	integer nz
	from par:	real    dz
}
 	
nt2=pad2(nt); nx2=pad2(nx); nz2=pad2(nz)

allocate:       complex data(nt2,nx2), modl(nz2,nx2)
allocate:       complex rdata(nt,nx), rmodl(nz,nx)

subroutine Phase(conj,nt,nx,nz,nt2,nx2,nz2,dt,dx,dz,data,modl,rdata,rmodl)
integer nt,nt2,nx,nx2,nz,nz2,conj,add
complex data(nt2,nx2), modl(nz2,nx2)
real    rdata(nt,nx), rmodl(nz,nx)
real    dt,dx,dz,v,fftfactor
integer esize,it,ix,iz

from par:	integer add=0 
from par:	real v=2000.
from history: 	integer esize

#call conjnull(conj,add, rdata,nt*nx, rmodl,nz*nx)
v=v/2.
if(conj==0){ 
	call sreed('in', rmodl, esize*nz*nx)
	do ix=1,nx{
	do iz=1,nz{
		modl(iz,ix)=cmplx(rmodl(iz,ix),0.)
		 }}
	}
else{
       	call sreed('in', rdata, esize*nt*nx)
	do ix=1,nx{
	do it=1,nt{
	     	 data(it,ix)=cmplx(rdata(it,ix),0.)
		}}
}

call phaseshift(conj,add,v,dt,dx,dz,nt2,nx2,nz2,modl,data)

fftfactor=1./nt
if(conj==0){
  	do ix=1,nx{
    	do it=1,nt{
      		rdata(it,ix)=real(data(it,ix))
		}}
       	call putch('n1','i',nt)
       	call putch('n2','i',nx)
       	call putch('n3','i',1)
       	call putch('o1','f',0.)
       	call putch('o2','f',0.)
       	call putch('d1','f',dt)
       	call putch('d2','f',dx)
 	call hclose()
       	call srite('out', rdata, esize*nt*nx)
}
else{
       	do ix=1,nx{
	do iz=1,nz{
      		rmodl(iz,ix)=real(modl(iz,ix))*fftfactor
		}}
      	call putch('n1','i',nz)
       	call putch('n2','i',nx)
       	call putch('n3','i',1)
       	call putch('o1','f',0.)
       	call putch('o2','f',0.)
       	call putch('d1','f',dz)
       	call putch('d2','f',dx)
 	call hclose()
       	call srite('out', rmodl, esize*nz*nx)
}
return;end
