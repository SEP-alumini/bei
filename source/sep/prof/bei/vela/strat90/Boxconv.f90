program Boxit
  use sep
  use boxconv

  implicit none
  integer                          :: i2,i3, n1,n2,n3, wide, stat
  real, dimension (:), allocatable :: x, y

  call sep_init()
  call from_history (n1,n2,n3)
  call from_par ("wide",wide,10)
  call sep_close()

  allocate (x (n1), y (n1 + wide - 1))
  call boxconv_init (wide, n1)

  do i2=1,n2 
     do i3=1,n3 
        call sep_read (x)
        stat = boxconv_lop (.false., .false., x, y)
        call sep_write (y, dim = n1)
     end do
  end do

  call boxconv_close ()
  deallocate (x, y)
  call exit (0)
end program Boxit









