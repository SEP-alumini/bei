program Seis
  use sep

  implicit none 
  integer                          :: kb3,kb4,nt,nx,nw,it,ix,jx,iw,it0,interv
  real, dimension (:), allocatable :: p, b, amp, q
  real                             :: scale,vdtodx,freq

  call sep_init ()
  call from_par ("n2",nx)
  call from_par ("n1",nt)
  call from_par ("nw",nw)
  call from_par ("vdtodx",vdtodx)
  call from_par ("freq",freq)

  call to_history ("n1", nt, "a.H")
  call to_history ("n2", nx, "a.H")
  call to_history ("esize", 4, "a.H")

  call to_history ("n1", nt, "b.H")
  call to_history ("n2", nx, "b.H")
  call to_history ("esize", 4, "b.H")
  call sep_close()

  allocate (amp (nx), b (nw), p (nt), q (nt))

  amp=0.
  interv=sqrt(160.)
  ix=1
  do while(ix<=nx) 
     amp(ix)=interv+3
     ix =ix+interv
     if (interv>1) interv=interv-1
  end do

  b = (/ (exp(-it*freq*.2)*sin(freq*it-.5),  t = 1,nw ) /)        !wavlet
  do ix = 1,nx                                           ! Compute seismograms
     !input space
     p = 0. ; q = 0. 

     if(amp(ix) /=0) then
        p(nt/2)=1. 
     else
        q(nt/2+1:nt/2+20)=1.
     end if

     call sep_write(q, file="a.H")

     !output space after Kirchoff like process
     p = 0.
     do jx=1,nx 
        if (amp(jx)==0) cycle                     !no contribution
        it0 = sqrt((nt/2.)**2+((ix-jx)/vdtodx)**2)
        scale = amp(jx)/it0
        do it = 1,min0(nw,nt-it0)
           p(it+it0) = p(it+it0) + scale*b(it)
        end do
     end do
     call sep_write(p, file="b.H")
  end do

  deallocate (amp, b, p, q)
  call exit(0)
end program Seis
