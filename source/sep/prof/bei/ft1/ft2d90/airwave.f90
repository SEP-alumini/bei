program FFT
  !% Test case for two-dimensional Fourier Transformation
  use sep

  implicit none
  integer, parameter                  :: nb = 4, nx = 64, nt = 64
  complex, dimension (nb), parameter  :: b = (/ 1., 3., 3., 1. /)
  complex, dimension (nt, nx)         :: cp
  integer                             :: ix, it, i

  call sep_init ()
  call to_history ("esize",8)
  call to_history ("n1",nt)
  call to_history ("n2",nx)
  call to_history ("label1","time")
  call to_history ("label2","space")
  call sep_close()

  cp=0.
  do ix=33,64
     do i=1,4 
        it = (ix-32)*2 + i-1
        if( 0 < it .and. it <= nt) cp(it,ix) = b(i)
     end do
  end do
  do ix =1,32
     do i=1,4 
        it = (32-ix)*2 + i-1
        if ( 0 < it .and. it <= nt) cp(it,ix) = b(i)
     end do
  end do
  call sep_write (cp)
  call exit(0)
end program FFT
