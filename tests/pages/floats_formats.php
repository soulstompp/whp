<?php
// The statements after the loops of probes/oracle-m3/numfmt.php and sprintf.php.
echo number_format(1234.5), "|", number_format(1234567.891, 2, ',', '.'), "|", number_format(1234567.891, 2, '', ''), "|", number_format(1234.5678, 3, '.', ' '), "\n";
echo number_format(1234, -2), "|", number_format("1234.5", 1), "|", number_format(1234.5, 2, '.', "\u{2009}"), "\n";
echo number_format(INF), "|", number_format(-INF, 2), "\n";
echo sprintf('%2$s %1$s %%', 'a', 'b'), "\n";
printf("%05d|%5.2f|%s\n", 42, 2.345, true); echo printf("x"), "\n";
echo abs(-7), abs(-7.5), abs(PHP_INT_MIN), " ", fdiv(1, 0), " ", fdiv(-1, 0), " ", max([3, 1.5, "9"]), min(2, "10", 3.5), "\n";
echo floor(-0.5), ceil(-0.5), " ", sqrt(16), " ", sqrt(2), "\n";
echo number_format(-0.001, 2), "|", number_format(-0.4), "|", number_format(-0.0, 1), "|", number_format(-0.004, 2, ',', '.'), "|", number_format(-0.005, 2), "\n";
