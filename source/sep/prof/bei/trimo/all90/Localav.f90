program Localav
  ! local averaging
  !
  ! < in.H Localav j2=50 > out.H
  !
  !%
  use sep

  implicit none
  integer                            :: i1,i2,n1,n2, j2, it, j
  real                               :: o2,d2
  real, dimension (:),   allocatable :: ave
  real, dimension (:,:), allocatable :: data

  call sep_init ()
  call from_history (n1, n2)
  call from_history ("d2",d2)
  call from_par ("j2",j2)
  call to_history ("d2",d2*j2)
  call to_history ("n2",n2/j2)
  call sep_close()

  allocate (data(n1,n2), ave(n1))
  call sep_read (data)
  do i2= 1, n2, j2 
     ave = sum (data(:,i2:min(n2,i2+j2-1)), dim=2)
     call sep_write (ave)
  end do

  deallocate (data, ave)
  call exit (0)
end program Localav

