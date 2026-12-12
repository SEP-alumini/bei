#
#
#	Vmodel.x   par=    > out.H
#
#
#	Program to create a 2-D parametric velocity model of the form:
#
#		v(z,x) = v0(z0,x0) + a1*z^b1 + a2*x^b2
#
#
#	v0=1.5	=	near-surface layer velocity

#	zv0=0	=	v=v0 for z<zv0
#	dzv0dx=0 =	zv0(x) = dzv0dx*(ix-1)*dx + zv0

#	a1=0.0	=	v(z) scalar in (a1*z^b1)
#	b1=0.5	=	v(z) exponent in (a1*z^b1)

#	a2=0	=	v(x) scalar in (a2*x^b2)
#	b2=0.5	=	v(x) exponent in (a2*x^b2)
#
#
#	David E. Lumley,	3/22/93
#
#	keyword		velocity model
#%


integer		n1,n2, nz,nx
from par:	integer	n1:nz, n2:nx=1
allocate:	real	v(nz,nx)


subroutine submain(v, nz,nx)

integer		nz,nx, n1,n2,n3
real		v(nz,nx)
integer		ix,iz
real		o1,d1, o2,d2, o3,d3
real		x0,dx, z0,dz
real		zv0, zv0x, dzv0dx, v0, a1,a2, b1,b2, x,z


from par:	real	o1:z0=0,d1:dz=1, o2:x0=0,d2:dx=1 
from par:	real	zv0=0, dzv0dx=0, v0=1.5, a1=0,a2=0, b1=0.5,b2=0.5

n1= nz; o1= z0; d1= dz;
n2= nx; o2= x0; d2= dx;
n3=1;  o3= 0;  d3=1; 

to history:	integer	n1, n2, n3
to history:	real	o1,d1, o2,d2, o3,d3
to history:	real	zv0, dzv0dx, v0, a1,a2, b1,b2

call hclose(0);


do ix=1,nx { 
  	x= (ix-1)*dx + x0
  	zv0x= dzv0dx*(ix-1)*dx + zv0

	do iz=1,nz {
		z= (iz-1)*dz + z0 - zv0x

		if(z.lt.0.) { v(iz,ix)= v0 }
		else { v(iz,ix)= v0 + a1* z**b1 + a2* x**b2 }

	}
}

call srite('out', v, nz*nx*4)

return;	end  

