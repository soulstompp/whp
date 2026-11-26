<?php
namespace A { const K = "A\\K"; }
namespace X { const K = "X\\K"; use const A\K; echo "1: ", K, " ", \X\K, "\n"; }
namespace Y { const K = "Y\\K"; echo "2: ", K, "\n"; use const A\K; echo "3: ", K, "\n"; }
