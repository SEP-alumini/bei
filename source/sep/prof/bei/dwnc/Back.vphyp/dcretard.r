
wide=2.

call initpar()
call vpfile ('junk.v')

call vpuorig ( -1.-wide, 0.)
call doit( wide)
call vpuorig ( -1.-wide-2.2*wide, 0.)
call doit( wide)

call vpendplot ()
call exit(0); end



subroutine doit(wide)
real v,t,z,sqrt,x,H,dt, tmax, wide
integer	labelsize, iz
labelsize = 12
H=9.			# height of top of frame
v=1.;	dx=.04;	dt=.4;	tmax=8.; dy=.3
call vpfat ( 2)
call vpumove (-wide,H-0.); 	call vpudraw (wide,H-0)
call vpumove (0,H-0.);		call vpudraw (0.,H-tmax)
call vpfat ( 0)
call vputext( wide-.3, H-       0.4, labelsize, 0, 'x')	
call vputext(     0.15,H- tmax+.03 , labelsize, 0, 't')	

#call vpuclip ( -wide-dx/2 ,H-tmax-dt/2+.5, wide+dx/2, H+.05)

do iz=1,3 {
	z = .25*iz*H
	call vppenup ()
	for( x=-wide+dx/2.; x<wide; x=x+dx) {
		t = sqrt(z**2+ x**2 )/v
		call vpupendn (x, H-t)
		}
	}
return; end


