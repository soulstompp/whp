<?php
namespace { function g() { return "global g"; } }
namespace A {
  for ($i = 0; $i < 2; $i++) { echo "1.$i: ", g(), "\n"; if ($i == 0) { function g() { return "A\\g"; } } } // refused here
  echo "2: ", g(), "\n";
}
