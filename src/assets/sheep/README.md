# 绵羊皮肤动画素材（待补）
设计：小白角（两侧小白羊角）、奶白卷毛羊装、无耳机/键盘/咖啡杯，粉色肉垫。
把下列 alpha webm（480x480，VP9 alpha，5秒左右循环/一次性）放进本目录，
并在 src/index.html 的 SHEEP_CLIPS 里把对应项从 null 改为路径即可启用：
- sheep-idle.webm      待机（站立轻晃/眨眼）
- sheep-graze.webm     吃草（低头啃草）—— 对应 coffee/陪它玩轮播
- sheep-jump.webm      跳栅栏 —— 对应 celebrate
- sheep-sleep.webm     草地睡觉 —— 对应 sleep
- sheep-wave.webm      挥爪（肉垫朝镜头）—— 对应 waking/点击
- sheep-working.webm   跟随打字（无键盘，可做原地小跑/点头节奏）
- sheep-making.webm    自主活动（追蝴蝶/滚草团）
在此之前绵羊皮肤用 sheep.png 静态图 + 呼吸浮动动画占位，动作触发弹跳。
新年绵羊版已就绪：../sheep-newyear-fireworks.webm（深色夜空卡片式呈现，不抠图以保留烟花）
