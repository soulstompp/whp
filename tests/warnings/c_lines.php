<?php
// A message names the line its escape or cast stands on, inside a string across lines too.
$x = 1;
echo "a

\400b";
echo "$x

\401c";
echo <<<EOT
  one
  two \402
  $x
  \403
  EOT;
echo "\404" . "
\405";
$s = (integer)
(boolean) 1;
echo "\0400\1777|\08\778\n";
echo "\n", ord("\400"), " ", ord("\777"), " ", ord("\477"), "\n";
