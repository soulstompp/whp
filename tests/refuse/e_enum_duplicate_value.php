<?php
echo "before\n";
enum E: int { case A = 1; case B = 1; }
echo E::A->name, "\n"; // refused here
