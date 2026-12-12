program Plot
  use sep

  implicit none
  real :: v,t,z,sqrt,x,x0,arg,theta, top, cornx,c1,c2

  call sep_init ()
  call from_par ("top",top,5.)
  call from_par ("c1",c1,.5)
  call from_par ("c2",c2,5.)
  v=1.
  call vpwfile ('7ab.v',5)

  call vpuorig (-c1,-.5)
  call vpuclip (0.,top-3.,4.,top)
  call vpumove (0.,top-0.);  call vpudraw (0.,top-4.)
  call vpumove (0.,top-0.);  call vpudraw (4.,top-0.)
  z=.4
  do while( z<4. ) 
     call vppenup ()
     x0 = z * tan( 6.283*45./360.)
     x=0.
     do while( x<4. ) 
        t = sqrt( z*z + (x-x0)**2 )/v
        call vpupendn (x,top-t)
        x=x+.01
     end do
     z=z+.4
  end do
  call vpuorig (-c2,-.5)
  call vpuclip (0.,top-3.,4.,top)
  call vpumove (0.,top-0.);  call vpudraw (0.,top-4.)
  call vpumove (0.,top-0.);   call vpudraw (4.,top-0.)
  t=.4
  do while( t<6. ) 
     call vppenup ()
     x0 = t / sin( 6.283*45./360.)
     theta=-89.5
     do while( theta<89.5 ) 
        z =      t * cos (6.28*theta/360.)
        x = x0 + t * sin (6.28*theta/360.)
        call vpupendn (x,top-z)
        theta=theta+1.
     end do
     t=t+.4
  end do

  call vpendplot ();  
  call exit(0);
end program Plot
