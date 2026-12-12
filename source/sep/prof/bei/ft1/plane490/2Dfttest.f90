program FFTest
  !!######################################################################
  !
  ! 	Testing program for 2-D fft
  !%
  use sep
  use fft

  implicit none
  integer                                :: nt,nx,it,ix
  logical                                :: s1, s2
  real                                   :: t0,dt,x0,dx,w0,dw,k0,dk, sig1,sig2
  real,    dimension  (:,:), allocatable :: rp
  complex, dimension  (:,:), allocatable :: cp

  call sep_init ()
  call from_par ("sig1",sig1,0.) ; s1 = (sig1 /= 0)
  call from_par ("sig2",sig2,0.) ; s2 = (sig2 /= 0)
  call from_par ("n1",nt,128) 
  call from_par ("n2",nx,64)
  call from_par ("d1",dt,0.008) ; call from_par ("o1",t0,0.5)
  call from_par ("d2",dx,0.05)  ; call from_par ("o2",x0,3.0)

  if (s1) then
     dw = 1./(nt*dt);	call to_history ("d1",dw)	
     w0 = -1./(2.*dt);	call to_history ("o1",w0)
  end if

  if (s2) then
     dk = 1./(nx*dx);	call to_history ("d2",dk)
     k0 = -1./(2.*dx);	call to_history ("o2",k0)
  end if
  call sep_close ()

  allocate (rp (nt,nx), cp (nt,nx))
  call sep_read (rp)			        !read in data
  cp=cmplx(rp,0.)	                        !copy to complex array

  !modify following lines to generate new data

  if (s1) call ft1axis(.false.,(sig1==-1.),cp)	!FFT along time axis
  if (s2) call ft2axis(.false.,(sig2==-1.),cp)	!FFT along spatial axis

  call sep_write (real(cp))			!write out data
  call exit(0)
end program FFTest
