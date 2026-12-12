program Velmod
  ! Synthetic velocity model.
  !	Velmod   xmin=-1. xmax=4.5 tmax=4. > junk.H
  !		vmax=100,  actually, smin=1/10.
  !%
  use sep

  implicit none
  integer 				:: n1, n2, ns, is
  real, dimension (:,:), allocatable	:: slow
  real 					:: o1,d1, s0,ds, x0, dx
  real					:: xmin, xmax, vmin, vmax, tmax
  real 					:: v1,v2,v3, s1,s2,s3

  call sep_init ()
  call from_par ("nt", n1, 100)
  call from_par ("nx", n2, 30)
  call from_par ("ns", ns, 25)

  call to_history ("n1",n1) 
  call to_history ("n2",n2)
  call to_history ("esize",4)

  call from_par ("tmax", tmax, 4.)
  call from_par ("xmax", xmax, 4.5 ) ; call from_par ("xmin", xmin, -1.)
  call from_par ("vmax", vmax, 100.) ; call from_par ("vmin", vmin, .25)

  call from_par ("o1", o1, 0.)
  call from_par ("x0", x0, xmin)
  call from_par ("s0", s0, 1./vmax)

  call from_par ("d1", d1, tmax/n1)
  call from_par ("dx", dx, (xmax-xmin)/(n2-1.))
  call from_par ("ds", ds, (1./vmin-1./vmax)/(ns-1.))

  call to_history ("o2",s0)
  call to_history ("d2",ds)
  call to_history ("label2","slowness(km/sec)")

  v1=.30;	v2=1.5;		v3=5.5;
  s1=1/v1;	s2=1/v2;	s3=1/v3;

  is = 1.5 + (s2-s0)/ds;	s2 = s0 + ds*(is-1)	! put s2 on mesh.
  call to_history ("velmod s", s2)

  call sep_close ()

  allocate (slow(n1,n2)) ; slow = 0.
  is= max(1., min(1.*ns, 1.5+(s1-s0)/ds)); slow(int(.25 * tmax/d1), is) = 3.
  is= max(1., min(1.*ns, 1.5+(s2-s0)/ds)); slow(int(.47 * tmax/d1), is) = 1.
  is= max(1., min(1.*ns, 1.5+(s2-s0)/ds)); slow(int(.10 * tmax/d1), is) = 1.
  is= max(1., min(1.*ns, 1.5+(s2-s0)/ds)); slow(int(.75 * tmax/d1), is) = 1.
  is= max(1., min(1.*ns, 1.5+(s2-s0)/ds)); slow(int(.94 * tmax/d1), is) = 1.
  is= max(1., min(1.*ns, 1.5+(s3-s0)/ds)); slow(int(.65 * tmax/d1), is) = 2.

  call sep_write (slow)

  deallocate (slow)
  call exit (0)
end program Velmod


