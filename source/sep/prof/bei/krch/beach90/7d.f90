program Fun
  !
  !% Fig 1.1-7d
  use sep

  implicit none
  integer,              parameter :: nt=20, nx=64,	nz=300,	nb=9
  real,                 parameter :: tras=  .02,	xras=.12, v=1.
  integer                         :: it, ix, iz, ib, it0, iz0, ix0
  real                            :: t,z,sqrt,x,x0,arg,theta, r
  real, dimension (nb), parameter :: b = (/ 1.,8.,28.,56.,70.,56.,28.,8.,1. /)
  real, dimension (nz,nx)         :: data

  call sep_init ()
  call to_history ("n1",nz)
  call to_history ("n2",nx)
  call to_history ("esize",4)
  call to_history ("d1",tras)
  call to_history ("d2",xras)
  call sep_close()

  data = 0.
  do it = 1, nt 
     it0 = (it*nz)/nt
     x0 = it0 / sin( 6.283*45./360.)
     theta=-89.95
     do while (theta<89.95) 
        z =      it0 * cos (6.28*theta/360.)
        x = x0 + it0 * sin (6.28*theta/360.)
        ix = x * tras/xras
        iz0 =  z
        r = sqrt((x-x0)**2+z*z)
        do ib=1,nb 
           iz = iz0+ib-1
           if(iz>1 .and. iz <= nz .and. ix>0 .and. ix <=nx) &
           data(iz,ix) = data(iz,ix) + b(ib)*r
        end do
        theta=theta+.1
     end do
  end do

  call sep_write (data)
  call exit(0)
end program Fun
