<?php
echo "1: ", pi(), "\n";
echo "2: ", var_export(pi(), true), "\n";
echo "3: "; var_dump(pi());
echo "4: ", var_export(pi() === M_PI, true), " ", M_PI, "\n";
echo "5: ", pi() * 2, " ", var_export(pi() * 2, true), " ", var_export(pi() / 2, true), "\n";
echo "6: ", round(pi(), 2), " ", number_format(pi(), 4), " ", sprintf("%.20f", pi()), " ", intval(pi()), "\n";
echo "7: ", (string) pi(), " ", strval(pi()), " ", pi() . "", " ", print_r(pi(), true), "\n";
echo "8: "; var_dump(-pi()); var_dump(pi() == 3.141592653589793);
