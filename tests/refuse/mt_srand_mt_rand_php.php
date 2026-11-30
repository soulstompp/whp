<?php
mt_srand(5);
echo mt_rand(), "\n";
mt_srand(5, 1); // refused here
echo mt_rand(), "\n";
