<?php
echo "before\n";
echo E::A->name, "\n"; // refused here
enum E { case A; }
