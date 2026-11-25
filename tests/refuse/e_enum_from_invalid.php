<?php
enum N: int { case One = 1; }
echo N::from(5)->name; // refused here
