#%
real v,t,z,sqrt,x,x0,arg,theta, top, cornx,c1,c2
from par:	real top=5., c1=.5, c2=5
v=1.
call vpwfile ('7ab.v',5)

#call vpstyle(1)
call vpuorig (-c1,-.5)
call vpuclip (0.,top-3.,4.,top)
call vpumove (0.,top-0.);  call vpudraw (0.,top-4.)
call vpumove (0.,top-0.);  call vpudraw (4.,top-0.)
#for( z=.4; z<4.; z=z+.4) {
z=.4
while( z<4. ) {
	call vppenup ()
	x0 = z * tan( 6.283*45./360.)
	#for( x=0.; x<4.; x=x+.01) {
	x=0.
	while( x<4. ) {
		t = sqrt( z*z + (x-x0)**2 )/v
		call vpupendn (x,top-t)
		x=x+.01
		}
	z=z+.4
	}
call vpuorig (-c2,-.5)
#call vpuclip (0.,0.,4.,3.)
call vpuclip (0.,top-3.,4.,top)
call vpumove (0.,top-0.);  call vpudraw (0.,top-4.)
call vpumove (0.,top-0.);   call vpudraw (4.,top-0.)
#for( t=.4; t<6.; t=t+.4 ) {
t=.4
while( t<6. ) {
	call vppenup ()
	x0 = t / sin( 6.283*45./360.)
	#for( theta=-89.5; theta<89.5; theta=theta+1.) {
	theta=-89.5
	while( theta<89.5 ) {
		z =      t * cos (6.28*theta/360.)
		x = x0 + t * sin (6.28*theta/360.)
			call vpupendn (x,top-z)
		theta=theta+1.
		}
	t=t+.4
	}
call vpendplot ();  
call exit(0);
end
