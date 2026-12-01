// SPDX-License-Identifier: AGPL-3.0-or-later
//! Simplified Chinese display words for built-in catalogue data and engine notices.
//! IDs, values, paths and user content never pass through this table in the model.

/// Built-in display text; unknown/custom words retain their original spelling.
pub(crate) fn builtin(text: &str) -> &str {
    match text {
        "A bright light shining into the lens: a glowing source, a streak across it, a faint ring, and reflections strung through the middle of the frame." => {
            "模拟强光照入镜头时的光源、光带和反射。"
        }
        "A brighter, lighter, closer voice. Pitch at 0 follows the amount." => {
            "使人声更明亮、轻柔和贴近。"
        }
        "A camera that will not keep still: a handheld drift, a nervous jitter or a quake, with a turn and a smear of its own." => {
            "模拟手持漂移、细微抖动或强烈震动。"
        }
        "A concert hall: long, even reflections." => "模拟音乐厅中较长、均匀的混响。",
        "A cool blue-white corona gathered off the picture's blown highlights by a golden-angle spiral blur - built from nothing, not a port of the stock halation." => {
            "从过曝高光中生成冷蓝白色光晕。"
        }
        "A cool, soft black and white with the shadows lifted, like a silver print." => {
            "柔和的冷色黑白效果，并提亮阴影。"
        }
        "A cool, sterile steel-and-teal grade, saturation held back." => {
            "加入冷峻的钢青色调并降低饱和度。"
        }
        "A film curve with a real toe and shoulder, warm halation around the lights, and grain that moves. Print stock, not a filter." => {
            "加入胶片曲线、高光暖色光晕和动态颗粒。"
        }
        "A freeze frame is made inside the clip." => "请将播放头放在片段内部，再创建定格画面。",
        "A freeze frame of a video needs its still." => "视频定格需要先生成对应的静止画面。",
        "A gentle, true-to-life lift: barely-there warmth, skin left alone." => {
            "轻微提亮和暖化画面，保持自然肤色。"
        }
        "A hand sweeps once round the face of the frame from twelve, leaving the next shot behind it." => {
            "从画面顶部开始，顺时针扫出下一个镜头。"
        }
        "A heavy warm fade with a yellowed, sun-bleached cast." => "加入浓重暖色、褪色和泛黄效果。",
        "A hit on every beat at the tempo you set, each knocked a different way, from the moment the clip or layer starts." => {
            "从片段起点开始，按设定节拍产生方向变化的震动。"
        }
        "A knob needs a name." => "参数缺少名称。",
        "A matte: blacks lifted, whites eased down, contrast low, and a soft bloom in the light with cream in it. Airy and flattering." => {
            "提亮黑位、柔化白部并加入奶油色光晕。"
        }
        "A metallic, modulated voice." => "产生金属质感的调制人声。",
        "A number in that edit is not a number." => "输入的数值无效，请检查后重试。",
        "A project keeps at least one timeline." => "工程必须至少保留一条时间线。",
        "A quick burst of light hides the cut: the last shot blows out and the next one comes out of the glare." => {
            "用短暂强光遮住镜头切换。"
        }
        "A round opening grows from the centre until the next shot fills the frame." => {
            "圆形开口从中心扩大，逐渐露出下一个镜头。"
        }
        "A selected clip no longer exists." => "选中的片段已不存在，请重新选择。",
        "A seventies print: matte blacks and whites, colour faded, greens gone to yellow, a soft vignette." => {
            "模拟七十年代相纸的褪色、哑光和柔和暗角。"
        }
        "A small old speaker: no top end, and a grain to the sound." => {
            "削弱高频并加入颗粒感，模拟老旧小音箱。"
        }
        "A small speaker on a long wave: narrow band, a little crunch." => {
            "模拟窄频收音机扬声器，带有轻微失真。"
        }
        "A soft bloom around the bright parts of the picture." => {
            "在画面明亮区域周围加入柔和光晕。"
        }
        "A soft bloom over the highlights that breathes in and out." => {
            "高光周围的柔和光晕交替增强和减弱。"
        }
        "A soft pink lift into the highlights, flattering and warm." => {
            "为高光加入柔和、温暖的粉色。"
        }
        "A soft, even blur." => "均匀、柔和地模糊画面。",
        "A soft, hazy bloom over lifted pastel blacks." => "提亮暗部并加入柔和朦胧的光晕。",
        "A straight line crosses the frame and leaves the next shot behind it." => {
            "用横跨画面的直线逐渐擦出下一个镜头。"
        }
        "A streak along a line, as if the camera panned." => "沿指定方向产生运动拖影。",
        "A studio plate: dense, bright and short." => "模拟录音棚金属板密集、明亮而短促的混响。",
        "A timeline keeps at least one lane." => "时间线必须至少保留一条轨道。",
        "A warm fade with dust drifting down through it and a light leak in one corner. The CPU shows the fade and a whisper of noise." => {
            "暖色渐变中加入飘落灰尘和角落漏光。"
        }
        "A warm over-exposed flash burns through the cut." => "以暖色过曝闪光连接两个镜头。",
        "A wash of warm light flares across the frame and the next shot is left behind it as it passes." => {
            "暖色漏光扫过画面，露出下一个镜头。"
        }
        "A worn tape playing back: the picture wobbles, a band of torn lines rolls down the frame, colours smear and the bottom edge frays." => {
            "模拟磨损磁带的画面摆动、撕裂条纹和边缘破损。"
        }
        "Across" => "横向",
        "Adjust" => "调整",
        "After Hours" => "深夜",
        "Age" => "年代感",
        "Air" => "空气感",
        "Air and presence: a lift above six kilohertz." => "提升高频，增加声音的明亮度和清晰感。",
        "Airy, breathy tone with attenuated low end and enhanced presence." => {
            "削弱低频并增强气声，模拟轻声耳语。"
        }
        "Amber" => "琥珀",
        "Amount" => "程度",
        "Analysing" => "分析中",
        "Analyzing" => "分析中",
        "Angle" => "角度",
        "Any" => "任意",
        "Aquamarine" => "海蓝宝石",
        "Arabic" => "阿拉伯文",
        "Atomic" => "原子",
        "Audio" => "音频",
        "Autumn" => "秋日",
        "Balance" => "平衡",
        "Barely there: neutral, a gentle curve, a touch more colour, and the reds calmed so a face reads even. What a talking head wants." => {
            "轻微增强曲线和色彩，保持自然、均匀的肤色。"
        }
        "Base (English)" => "基础模型（仅英语）",
        "Base (Multilingual)" => "基础模型（多语言，支持中文）",
        "Basic" => "基础",
        "Bass" => "低音",
        "Beat Pulse" => "节拍脉冲",
        "Beat Shake" => "节拍抖动",
        "Bengali" => "孟加拉文",
        "Best quality offered, any language." => "当前提供的较高识别质量，支持多种语言。",
        "Big square pixels." => "将画面转为大块方形像素。",
        "Bits" => "位深",
        "Black & White" => "黑白",
        "Black and white pushed hard: deep blacks, bright whites, nothing in between." => {
            "强化黑白对比，突出深黑与亮白。"
        }
        "Black and white through a coloured filter: red darkens skies and lightens skin, green does the reverse. A little grain if you want it." => {
            "通过彩色滤镜生成黑白画面，并可加入颗粒。"
        }
        "Black level" => "黑位",
        "Blackletter" => "哥特黑体",
        "Blacks" => "黑色区域",
        "Blacks crushed by a film toe, colour drained, bronze through the middle, cool in the shadows, the corners closing in." => {
            "压低黑位，降低饱和度，加入青铜中间调和冷色阴影。"
        }
        "Bleach Bypass" => "漂白旁路",
        "Bleed" => "溢色",
        "Blinds" => "百叶窗",
        "Block" => "块状",
        "Bloom Pulse" => "辉光脉冲",
        "Blue" => "蓝色",
        "Blue in the shadows and midtones, highlights and skin left neutral, contrast up. Cities at dusk." => {
            "为阴影和中间调加入蓝色，保持高光与肤色中性。"
        }
        "Blur" => "模糊",
        "Blur Dissolve" => "模糊溶解",
        "Blur Frame" => "模糊边框",
        "Blush" => "腮红",
        "Body" => "饱满度",
        "Bold caption" => "粗体字幕",
        "Both shots go soft towards the cut and the swap happens inside the blur, then the next one comes back into focus." => {
            "两个镜头在模糊中切换，随后重新清晰。"
        }
        "Both shots twist round the centre like water down a drain, and the next one untwists out of the whirl." => {
            "围绕画面中心扭转两个镜头，再从旋涡中展开。"
        }
        "Bottom onto Top" => "下方向上覆盖",
        "Bottom to Top" => "从下到上",
        "Breathe" => "呼吸",
        "Bright" => "明亮",
        "Bright First" => "亮部优先",
        "Bright and matte: whites soft and cool, blacks lifted well off the floor, colour quiet. The clean minimal look of a white room." => {
            "提亮黑位，柔化冷白色和色彩，形成干净的哑光画面。"
        }
        "Brighten" => "提亮",
        "Brighter or darker by stops of light, as the lens would make it, highlights kept." => {
            "按曝光档数调整明暗，同时保留高光。"
        }
        "Brightness" => "亮度",
        "Brings the whole clip to one loudness, the way broadcast and the platforms expect." => {
            "将整段音频调整至一致的目标响度。"
        }
        "Bronze" => "古铜",
        "Candy" => "糖果",
        "Cartoon" => "卡通",
        "Cathedral" => "教堂",
        "Centre X" => "中心 X",
        "Centre Y" => "中心 Y",
        "Chill" => "清冷",
        "Chinese" => "中文",
        "Chinese (Traditional)" => "繁体中文",
        "Chipmunk" => "花栗鼠",
        "Choose two or more clips to consolidate." => "请先选择至少两个片段再整合。",
        "Chroma Key" => "色度抠像",
        "Chromatic Aberration" => "色差",
        "Chromatic slice tear and digital pixel displacement transition." => {
            "通过彩色切片撕裂和像素位移切换镜头。"
        }
        "Cinematic" => "电影",
        "Circle" => "圆形",
        "City Lights" => "城市灯光",
        "Clarity" => "清晰度",
        "Classic Chrome" => "经典铬色",
        "Clean" => "干净",
        "Clears the room out of a recording: rumble, hiss, sibilance and uneven level." => {
            "减少低频噪声、嘶声和齿音，并均衡人声音量。"
        }
        "Clip black" => "黑色裁切",
        "Clip white" => "白色裁切",
        "Clips above other visible content cannot be merged into an opaque video." => {
            "这些片段下方还有可见内容，无法合并为不透明视频。"
        }
        "Clock Wipe" => "时钟擦除",
        "Close Sideways" => "左右闭合",
        "Close Up and Down" => "上下闭合",
        "Cloudless Sky" => "晴空",
        "Code" => "代码",
        "Color" => "色彩",
        "Color Wheels" => "色轮",
        "Colour" => "色彩",
        "Colour Split" => "色彩分离",
        "Colour bleeding sideways, scan lines, softness, tape noise and too much saturation, with the slight vertical smear of a worn head." => {
            "模拟录像带的串色、扫描线、柔化和磁带噪声。"
        }
        "Colour filter" => "彩色滤镜",
        "Colour that sings and contrast that bites, with a little edge: the look that reads as a better camera. Skin is held back from the boost." => {
            "增强色彩、对比与清晰度，同时克制肤色变化。"
        }
        "Comic" => "漫画",
        "Contrast" => "对比度",
        "Contrast Pop" => "鲜明对比",
        "Cool" => "冷色",
        "Cool Blue" => "冷蓝",
        "Cool, hazy and drained, with the wet reflections lifted and blooming. Street-level walks at the end of the day." => {
            "加入冷淡雾感，并提亮湿润地面的反射光。"
        }
        "Coolness" => "冷调",
        "Corona" => "日冕",
        "Crisper edges." => "增强画面边缘的清晰度。",
        "Cube" => "立方体",
        "Curves" => "曲线",
        "Cutout" => "抠像",
        "Cyberpunk" => "赛博朋克",
        "Cyrillic" => "西里尔字母",
        "Dancing grain, the texture of film stock." => "加入随时间变化的胶片颗粒。",
        "Dark First" => "暗部优先",
        "Darken Background" => "压暗背景",
        "Darkened corners that draw the eye to the middle." => "压暗画面四角，引导视线集中到中央。",
        "Daylight footage made to pop: midtones lifted, colour brought up where it is muted, a breath of mint in the brightest whites, skin left alone." => {
            "提亮中间调，增强较淡的色彩，并保留肤色。"
        }
        "Decay" => "衰减",
        "Deep" => "深沉",
        "Deep blacks, a cool cast over everything but the lamps, colour low, a little grain. Late-night desk and monologue footage." => {
            "压低黑位，加入冷色与轻微颗粒，适合夜间独白。"
        }
        "Deeper shadows, brighter highlights." => "加深阴影并提亮高光。",
        "Delay" => "延迟",
        "Delicious" => "美味",
        "Depth" => "深度",
        "Desaturated and blue, the blacks lifted to a matte wintry haze." => {
            "降低饱和度，加入蓝色与冬日哑光雾感。"
        }
        "Desaturated and heavy, with a cold cast into the shadows and the corners dimmed." => {
            "降低饱和度，加入冷色阴影和暗角。"
        }
        "Diner" => "餐馆招牌",
        "Direction" => "方向",
        "Dissolve" => "溶解",
        "Distort" => "扭曲",
        "Distorted" => "失真",
        "Doors" => "开门",
        "Dot size" => "点大小",
        "Down" => "向下",
        "Drained colour, a green-cyan cast, a hard toe, and a heavy vignette. For the season." => {
            "降低色彩，加入青绿色、强对比和浓重暗角。"
        }
        "Drawing" => "绘制中",
        "Dread" => "惊悚",
        "Dreamy" => "梦幻",
        "Drive" => "驱动",
        "Driven hard and clipped." => "增强驱动并削波，产生失真音色。",
        "Drop" => "下落",
        "Duotone" => "双色调",
        "Dust" => "尘埃",
        "Echo" => "回声",
        "Edge softness" => "边缘柔和度",
        "Editorial" => "杂志排版",
        "Effects" => "效果",
        "Encoding" => "编码中",
        "Enhance Voice" => "增强人声",
        "Even" => "均匀",
        "Everyday" => "日常",
        "Exposure" => "曝光",
        "Faces brightened and evened: skin lifted, reds calmed, the balance neutral, the rest of the frame left where it was." => {
            "提亮并均匀肤色，保持中性白平衡。"
        }
        "Fade" => "淡化",
        "Fade to Black" => "淡至黑色",
        "Fade to White" => "淡至白色",
        "Faded, warm and grainy: an old home movie run through a projector." => {
            "模拟暖色、褪色并带有颗粒的老家庭电影。"
        }
        "Falling Dust" => "落尘",
        "Fashion" => "时尚",
        "Fastest draft, any language." => "快速生成初稿，支持多种语言。",
        "Fastest draft. Rough on names and punctuation." => {
            "快速生成初稿，人名与标点可能需要校对。"
        }
        "Film" => "胶片",
        "Film Burn" => "胶片灼烧",
        "Film Grain" => "胶片颗粒",
        "Film run through an old projector: faded warm colour, grain, dark corners, a frame that weaves and flickers, scratches and dust." => {
            "模拟褪色胶片的颗粒、闪烁、划痕、灰尘和暗角。"
        }
        "Finishing" => "正在完成",
        "Fisheye" => "鱼眼",
        "Flash" => "闪光",
        "Flashes of light over and over at a steady speed, like a club light." => {
            "按固定速度反复闪光，模拟频闪灯。"
        }
        "Flat bands of colour with inked edges, like a printed comic." => {
            "将画面转为平面色带和墨线边缘，模拟印刷漫画。"
        }
        "Flat bands of colour, like a screen print." => "减少颜色层次，形成平面的色带。",
        "Flicker" => "闪烁",
        "Flip" => "翻转",
        "Float" => "漂浮",
        "Food" => "美食",
        "Four" => "四格",
        "Four Ways" => "四向",
        "Fresh" => "清新",
        "Friendly" => "亲和",
        "Gain" => "增益",
        "Gamma" => "伽马",
        "Gap" => "间距",
        "Gap Colour" => "间隙颜色",
        "Gaussian Blur" => "高斯模糊",
        "Glitch" => "故障",
        "Glitch Warp" => "故障扭曲",
        "Glow" => "辉光",
        "Gold" => "金色",
        "Golden Hour" => "黄金时刻",
        "Grain" => "颗粒",
        "Greek" => "希腊文",
        "Green" => "绿色",
        "Greens" => "绿色区域",
        "Greens and blues pushed richer, the punch a travel shot wants." => {
            "增强绿色和蓝色，适合旅行风景。"
        }
        "Greens pulled toward amber, the picture dipped in fall light." => {
            "将绿色偏向琥珀色，营造秋日暖光。"
        }
        "Hairline" => "纤细",
        "Halation" => "光晕",
        "Halftone" => "半色调",
        "Hall" => "大厅",
        "Handheld" => "手持",
        "Handwritten" => "手写",
        "Harsh, mid-focused projection from a handheld megaphone." => {
            "模拟手持扩音器尖锐、集中的中频声音。"
        }
        "Haze" => "薄雾",
        "Heart" => "爱心",
        "Heartbeat" => "心跳",
        "Heat" => "热度",
        "Hebrew" => "希伯来文",
        "High-Contrast Mono" => "高对比黑白",
        "Higher and squeakier." => "提高音调，产生尖细的声音。",
        "Highlights" => "高光",
        "Hindi" => "印地文",
        "Hit Length" => "冲击时长",
        "Impact" => "冲击",
        "In" => "入场",
        "Include both sides of a transition in the merge." => "合并时请同时选中转场两侧的片段。",
        "Indie" => "独立电影",
        "Ink" => "墨水",
        "Instant Print" => "拍立得",
        "Invert" => "反转",
        "Iris" => "光圈",
        "Japanese" => "日文",
        "Jitter" => "抖动",
        "Kaleidoscope" => "万花筒",
        "Keep brightness" => "保持亮度",
        "Key colour" => "抠像颜色",
        "Keys out a green or blue screen - found by itself, or the colour picked off the picture - even where it is unevenly lit, cleaning its colour off the edges and the spill off the subject. For a black background, use Remove Black." => {
            "移除绿色或蓝色背景并清理边缘溢色；黑底请使用去除黑色。"
        }
        "Keys out the dark of the picture - fire, smoke or sparks shot on black - or, inverted, the light." => {
            "按亮度移除暗部或亮部，适合黑底火焰、烟雾和火花。"
        }
        "Korean" => "韩文",
        "Late light: a warm balance that keeps its brightness, orange in the highlights, a whisper of magenta in the shadows, blacks lifted a touch." => {
            "加入夕阳般的暖色高光和轻微洋红阴影。"
        }
        "Latin" => "拉丁字母",
        "Left" => "左",
        "Left onto Right" => "左方向右覆盖",
        "Left to Right" => "从左到右",
        "Length" => "长度",
        "Lens Flare" => "镜头光晕",
        "Levels" => "色阶",
        "Lift" => "暗部色轮",
        "Lift, gamma and gain: the shadows, midtones and highlights each pushed towards a hue and made brighter or darker." => {
            "分别调整阴影、中间调和高光的色相与亮度。"
        }
        "Light" => "光影",
        "Light Leak" => "漏光",
        "Light Leak Flash" => "漏光闪光",
        "Light X" => "光源 X",
        "Light Y" => "光源 Y",
        "Light leak" => "漏光",
        "Lightness" => "明度",
        "Lights" => "灯光",
        "Linear Wipe" => "线性擦除",
        "Linen" => "亚麻",
        "Lines" => "线条",
        "Listening" => "正在识别语音",
        "Lo-fi" => "低保真",
        "Loading" => "加载中",
        "Low contrast, pink and lavender in the light, and a soft bloom over it all. The dreamy one." => {
            "在低对比画面中加入粉紫色高光和柔和光晕。"
        }
        "Low light opened up: shadows lifted with the noise softened before it rises, whites held, the blue of the night kept." => {
            "提亮暗处并柔化噪声，保留夜景蓝色与高光。"
        }
        "Lower and fuller." => "降低音调，使声音更低沉、饱满。",
        "Lower third" => "底部标题",
        "Luma" => "亮度",
        "Luma Key" => "亮度抠像",
        "Luma Wipe" => "亮度擦除",
        "Luminous" => "发光",
        "Magenta and cyan pushed hard, a saturated retro-synth cast." => {
            "强化洋红和青色，形成复古合成器风格。"
        }
        "Magenta in the shadows, cyan in the highlights, hard contrast, colour turned up, and the lights themselves blooming. Night streets and signage." => {
            "加入洋红阴影、青色高光、强对比和霓虹光晕。"
        }
        "Magenta into the shadows, cyan into the light, pushed hard and neon-bright." => {
            "在阴影中加入洋红，在高光中加入青色，形成霓虹色调。"
        }
        "Marker" => "记号笔",
        "Matte" => "哑光",
        "Medium" => "中",
        "Megaphone" => "扩音器",
        "Merged pieces must touch." => "要合并的片段必须首尾相接。",
        "Mint Haze" => "薄荷雾",
        "Mirror" => "镜像",
        "Mission" => "任务",
        "Mixing audio" => "正在混合音频",
        "Mono" => "单色",
        "Moody" => "情绪",
        "More low end." => "增强低频。",
        "More or less contrast in stops about middle grey, highlights past white kept and black never crushed." => {
            "围绕中灰调整对比，保留超白高光和黑部细节。"
        }
        "More sparkle." => "增强高频，增加声音的亮度。",
        "Mosaic" => "马赛克",
        "Motion Blur" => "运动模糊",
        "Muted and green-teal through the midtones, a gentle film curve, warmth only where a face is. The quiet grade of an indie film." => {
            "加入低饱和青绿色中间调和柔和胶片曲线。"
        }
        "Muted highlights and deep, open shadows: the restrained look of a classic colour negative." => {
            "柔化高光并加深阴影，模拟克制的彩色负片风格。"
        }
        "Muxing" => "正在封装",
        "Mystery" => "神秘",
        "Natural" => "自然",
        "Neon" => "霓虹",
        "Night" => "夜色",
        "Night city: the lights and signs made vivid and blooming, blacks kept deep and cool, faces left clean. Made for the strip." => {
            "增强夜景灯光和招牌的色彩与光晕，保留冷暗背景。"
        }
        "Nine" => "九格",
        "Noir" => "黑色电影",
        "Noise" => "噪点",
        "Noise Reduction" => "降噪",
        "Normalize Loudness" => "响度标准化",
        "Notes" => "笔记",
        "Noticeably better wording; a few times slower." => "识别准确度更好，处理速度相对较慢。",
        "Old Film" => "老电影",
        "One half of the picture reflected onto the other, or one quarter into all four corners." => {
            "将半幅画面镜像，或将四分之一画面复制到四角。"
        }
        "One hard hit when the clip or layer starts: the frame jolts, punches in and rings out. Drop it on the beat." => {
            "在片段起点加入震动和快速推进，适合节拍重音。"
        }
        "One repeat, fading." => "加入逐渐衰减的回声。",
        "One shot melts evenly into the next." => "前一个镜头平滑融入下一个镜头。",
        "One unbroken push of the camera: into the last shot and on out of it into the next, streaked by the speed." => {
            "以连续推进和速度拖影连接两个镜头。"
        }
        "Only a template's slot can be filled." => "只能将素材放入模板的素材槽。",
        "Only clips on one lane can be consolidated." => "只能整合同一轨道上的片段。",
        "Only pieces of one clip can be merged." => "只能合并由同一个素材切分出的片段。",
        "Only pieces on one lane can be merged." => "只能合并同一轨道上的片段。",
        "Open Sideways" => "左右展开",
        "Open Up and Down" => "上下展开",
        "Order" => "顺序",
        "Organic overexposed film burn flash bridging the cut." => {
            "以自然的胶片过曝漏光闪烁连接镜头。"
        }
        "Out" => "出场",
        "Overlapping clips cannot be merged." => "相互重叠的片段无法合并。",
        "Persian" => "波斯文",
        "Phone voice" => "系统语音",
        "Picture Size" => "画面大小",
        "Pieces can be merged only in the order they were cut." => "请按原来的切分顺序合并片段。",
        "Pink Fuzz" => "粉色绒光",
        "Pitch" => "音高",
        "Pixel" => "像素",
        "Pixelate" => "像素化",
        "Plate" => "板式混响",
        "Point and Shoot" => "随拍",
        "Pop" => "弹出",
        "Portrait" => "人像",
        "Poster" => "海报",
        "Posterize" => "色调分离",
        "Prism Shake" => "棱镜抖动",
        "Protect skin" => "保护肤色",
        "Pulse" => "脉冲",
        "Punch" => "冲击",
        "Push" => "推进",
        "Quake" => "震动",
        "RGB Flash" => "RGB 闪光",
        "RGB Split" => "RGB 分离",
        "Radio" => "收音机",
        "Radius" => "半径",
        "Ready" => "就绪",
        "Reattach detached audio before merging its video clips." => {
            "请先重新附加已分离的音频，再合并视频片段。"
        }
        "Rectangle" => "矩形",
        "Red" => "红色",
        "Red and blue pulled apart towards the edges, the colour fringing of a cheap lens." => {
            "在画面边缘分离红蓝通道，模拟镜头色差。"
        }
        "Red, green and blue each shake on their own, so every edge fringes with colour as the frame trembles." => {
            "让红、绿、蓝通道分别震动，形成彩色边缘。"
        }
        "Red, green and blue jump apart in a bright hit and snap back, again and again." => {
            "让三色通道在明亮冲击中分离再复合。"
        }
        "Red, green and blue tear apart through the cut, each switching shots at its own moment, and lock back together." => {
            "让三色通道在不同时间切换镜头，再重新重合。"
        }
        "Remove Black" => "移除黑色",
        "Rendering" => "渲染中",
        "Result" => "结果",
        "Retro" => "复古",
        "Retro 70s" => "七十年代复古",
        "Retro Cartoon" => "复古卡通",
        "Richer colour where it is muted, without blowing out what is already strong." => {
            "优先增强较淡的色彩，避免已鲜艳区域过饱和。"
        }
        "Richer or greyer colour, about each pixel's own brightness." => {
            "在保留亮度的同时增强或减弱色彩。"
        }
        "Right" => "右",
        "Right onto Left" => "右方向左覆盖",
        "Right to Left" => "从右到左",
        "Rings run out from the middle as if a stone hit water, and the next shot spreads out behind them." => {
            "从中心扩散水波，并逐渐露出下一个镜头。"
        }
        "Ripple" => "波纹",
        "Rise" => "上升",
        "Robot" => "机器人",
        "Rolling Band" => "滚动条带",
        "Room" => "房间",
        "Rose" => "玫瑰",
        "Rosy" => "玫瑰色",
        "Rotation" => "旋转",
        "Russian" => "俄文",
        "Saturated and bright, the water pushed teal." => "增强明亮饱和色彩，并将水面偏向青色。",
        "Saturation" => "饱和度",
        "Scenery" => "风景",
        "Sci-Fi" => "科幻",
        "Scratches and Dust" => "划痕与灰尘",
        "Scribble" => "涂鸦",
        "Select every clip inside the span to merge." => "请选中合并范围内的所有片段。",
        "Select two or more distinct video clips to merge." => {
            "请先选择至少两个不同的视频片段再合并。"
        }
        "Select video clips on the same track to merge." => "请在同一轨道选择要合并的视频片段。",
        "Semitones" => "半音",
        "Sepia that keeps its contrast and its highlights, so it reads as old film rather than a brown wash." => {
            "保留对比和高光的复古棕褐色胶片效果。"
        }
        "Shadows" => "阴影",
        "Shake" => "抖动",
        "Shape" => "形状",
        "Shape Wipe" => "形状擦除",
        "Sharpen" => "锐化",
        "Shift" => "偏移",
        "Shifts the picture towards candlelight." => "将画面偏向烛光般的暖色调。",
        "Shifts the picture towards daylight shade." => "将画面偏向日光阴影的冷色调。",
        "Shrink / grow" => "缩小/扩大",
        "Sideways" => "左右",
        "Silver" => "银色",
        "Size" => "大小",
        "Skies deeper and bluer, foliage cooler and calmer, the rest of the picture and every face untouched. Travel footage." => {
            "加深天空蓝色并冷却植被颜色，保留其他区域和肤色。"
        }
        "Skin warmed toward peach and softened, shadows lifted so lines ease, contrast low. Portraits and talking heads; it is meant to run at half strength." => {
            "柔化肤色并加入桃色暖调，提亮阴影、降低对比。"
        }
        "Sky" => "天空",
        "Slices" => "切片",
        "Slide" => "滑动",
        "Slide down" => "向下滑动",
        "Slide left" => "向左滑动",
        "Slide right" => "向右滑动",
        "Slide up" => "向上滑动",
        "Slow" => "慢",
        "Small (English)" => "小型模型（仅英语）",
        "Small (Multilingual)" => "小型模型（多语言，支持中文）",
        "Soft Light" => "柔光",
        "Soft cinema: blacks lifted, the light blooming warm, shadows a touch cool, skin kept. The look of a story told in a window seat." => {
            "提亮黑位，加入暖色光晕和略冷的阴影，保持肤色。"
        }
        "Soft green through the midtones and whites, colour muted, a light matte. The trend look, gentle enough for a face." => {
            "加入柔和薄荷绿、低饱和色彩与轻微哑光。"
        }
        "Soften" => "柔化",
        "Softness" => "柔和度",
        "Solid captions, any language." => "稳定的字幕识别，支持多种语言。",
        "Space" => "空间",
        "Speed" => "速度",
        "Spill" => "溢色",
        "Spin" => "旋转",
        "Split" => "分割",
        "Split & Mirror" => "分割与镜像",
        "Split Screen" => "分屏",
        "Spooky" => "诡异",
        "Spread" => "扩散",
        "Squash" => "挤压",
        "Stadium" => "体育场",
        "Star" => "星形",
        "Starting" => "准备中",
        "Status" => "状态",
        "Stencil" => "镂空模板",
        "Stone and height: reflections that take a while to arrive." => {
            "模拟高大教堂中延迟到达的混响。"
        }
        "Strength" => "强度",
        "Strips" => "条带",
        "Strobe" => "频闪",
        "Studio voice" => "工作室语音",
        "Style" => "样式",
        "Stylised" => "风格化",
        "Stylize" => "风格化",
        "Submerged beneath the surface with heavy low-pass filtering." => {
            "通过强低通滤波模拟水下声音。"
        }
        "Super 8" => "超八胶片",
        "Sway" => "摆动",
        "Sweet" => "甜美",
        "Swing" => "摇摆",
        "Swirl" => "旋涡",
        "Takes out a black background - fire, sparks, smoke, light leaks or a logo shot on black - keeping its glow as see-through light, with no dark fringe, over whatever is beneath and in an export with transparency." => {
            "移除黑色背景并保留发光与透明边缘，适合火花、烟雾和标志。"
        }
        "Takes the hum and hiss out from under the voice." => "降低人声背景中的嗡声和嘶声。",
        "Target" => "目标",
        "Teal" => "青绿",
        "Teal & Orange" => "青橙",
        "Teal in the shadows, orange in the highlights, skin held as skin, a film curve over it. The blockbuster grade, and the most requested look there is." => {
            "加入青色阴影、橙色高光和胶片曲线，保留自然肤色。"
        }
        "Tech" => "科技",
        "Telephone" => "电话",
        "Temperature" => "色温",
        "Tempo" => "节奏",
        "Thai" => "泰文",
        "That timeline is placed inside another; take it out of there first." => {
            "这条时间线已嵌套在另一条时间线中，请先解除嵌套。"
        }
        "That track no longer exists." => "该轨道已不存在。",
        "The 2000s point-and-shoot: hard flash, whites blown, colour up, a cool cyan cast, over-sharpened with the sensor's noise." => {
            "模拟早期数码相机的强闪光、偏青色、锐化和噪声。"
        }
        "The bulge of a very wide lens." => "模拟超广角镜头的鼓起畸变。",
        "The café look: warm brown through the middle, greens muted to olive, contrast eased. Cosy, and kind to wood and skin alike." => {
            "加入温暖棕色中间调、柔和对比与橄榄色植被。"
        }
        "The camera lunges into the last shot in a rush of streaks, and the next one rushes back out to meet it." => {
            "通过快速推进的拖影切换镜头，再反向展开。"
        }
        "The camera whips sideways so fast the frame smears, and lands on the next shot." => {
            "通过快速横向甩镜和模糊连接两个镜头。"
        }
        "The closest to a studio voice; reads in a stock voice or any sample of your own. English, slow, a gigabyte." => {
            "支持内置音色与参考录音复刻。英语模型，运行较慢，约需下载 1 GB。"
        }
        "The early reflections of a room." => "模拟小房间的早期声波反射。",
        "The frame turns over in strips like window blinds, one after another, the next shot on their backs." => {
            "画面像百叶窗一样分条翻转，露出下一个镜头。"
        }
        "The frame whirls round, blurring as it turns, and the next shot spins out of the turn and comes to rest." => {
            "画面旋转并模糊，切换后逐渐停稳。"
        }
        "The instant print: a cream matte, warm highlights, cyan creeping into the shadows, a little softness in the corners." => {
            "加入奶油色哑光、暖色高光、青色阴影和柔和边角。"
        }
        "The last shot breaks into growing squares that turn over one by one to the next, then sharpen back into a picture." => {
            "画面分裂为逐渐变大的方块，再重组成下一个镜头。"
        }
        "The last shot splits down the middle and both halves slide away, opening onto the next one - or the next shot closes in from both sides." => {
            "画面像双扇门一样从中间打开，或从两侧合拢。"
        }
        "The light stutters and dips at random, like a failing bulb or an old projector." => {
            "随机改变亮度，模拟老放映机或故障灯泡。"
        }
        "The manual colour panel every picture clip carries: exposure, tone, balance, sharpness and edge." => {
            "手动调整曝光、色调、白平衡、锐度和边缘。"
        }
        "The narrow band of a phone line." => "模拟电话线路的窄频声音。",
        "The next shot glides in over the last one and settles, casting a soft shadow on the shot it covers." => {
            "下一个镜头滑入并覆盖前镜头，边缘带有柔和阴影。"
        }
        "The next shot shoves the last one out of frame, both moving as one, with a streak of motion blur at full speed." => {
            "下一个镜头将前镜头推出画面，并带有运动拖影。"
        }
        "The next shot shows through a circle, heart or star that grows from the centre until it covers the frame." => {
            "以从中心扩大的圆形、心形或星形切换镜头。"
        }
        "The next shot shows through the last one's brightest parts first and spreads into the shadows, or the other way round." => {
            "按亮度顺序，从高光到阴影或反向切换镜头。"
        }
        "The outgoing shot fades down to black, then the incoming one fades up out of it." => {
            "前镜头渐暗至黑色，再渐显下一个镜头。"
        }
        "The outgoing shot fades up to white, then the incoming one fades down out of it." => {
            "前镜头渐亮至白色，再显现下一个镜头。"
        }
        "The picture as if lit warmer or cooler, and turned towards magenta or green, as the eye adapts to the light." => {
            "调整冷暖以及洋红、绿色偏移，模拟视觉对白光的适应。"
        }
        "The picture breaks into torn bands that jump sideways and flicker between the two shots until the next one holds." => {
            "通过横向跳动的撕裂条带切换镜头。"
        }
        "The picture brightens on every beat of a tempo and falls back between them. Put the clip where the first beat lands." => {
            "按设定节拍提亮画面，节拍之间恢复亮度。"
        }
        "The picture printed in two colours: one for the shadows and one for the highlights, blended through the tones between." => {
            "以两种颜色分别表现阴影和高光，并在中间平滑混合。"
        }
        "The picture punches in on every beat of a tempo and eases back out, streaked by the speed of the zoom." => {
            "按设定节拍快速推进画面，再平滑退回。"
        }
        "The picture reduced to a grid of black and white dots." => "将画面转为黑白网点。",
        "The picture reflected round the centre into a ring of mirrored slices that can turn slowly." => {
            "围绕中心重复镜像切片，并可缓慢旋转。"
        }
        "The picture repeated in tiles: two side by side or stacked, three, four or nine, with a gap between them." => {
            "将画面排列成横向、纵向或多格分屏。"
        }
        "The picture shrunk in the middle of the frame over a blurred, enlarged copy of itself, with a soft shadow round its edge." => {
            "将画面缩小居中，以放大的模糊副本填充背景。"
        }
        "The picture's levels bent along curves you draw: luma for brightness alone, then red, green and blue." => {
            "通过亮度和红、绿、蓝曲线调整画面层次。"
        }
        "The project has no more room for new things." => "工程已达到可添加对象的数量上限。",
        "The red-orange halo film lays around its blown highlights, where light passes through the emulsion, scatters off the backing and comes back." => {
            "在过曝高光边缘加入胶片式红橙色光晕。"
        }
        "The silver-retention film process: colour washed out, contrast pushed hard." => {
            "降低饱和度并增强对比，模拟留银胶片效果。"
        }
        "The sweet spot: solid captions at ~10x realtime." => "兼顾识别效果与速度。",
        "The two shots are neighbouring faces of a box that turns a quarter of the way round, with the turning-away face falling into shade." => {
            "两个镜头像立方体相邻表面一样旋转切换。"
        }
        "There is no timeline open." => "请先打开一条时间线。",
        "Three Across" => "横向三格",
        "Three Down" => "纵向三格",
        "Threshold" => "阈值",
        "Tile Size" => "网格大小",
        "Tiles" => "网格",
        "Tint" => "色调",
        "Tiny (English)" => "微型模型（仅英语）",
        "Tiny (Multilingual)" => "微型模型（多语言，支持中文）",
        "Title" => "标题",
        "Tone" => "色调",
        "Top onto Bottom" => "上方向下覆盖",
        "Top to Bottom" => "从上到下",
        "Transcribing" => "正在转写",
        "Treble" => "高音",
        "Tropical" => "热带",
        "Tuning the flux" => "正在调整效果",
        "Turn Speed" => "旋转速度",
        "Turns" => "圈数",
        "Twist" => "扭转",
        "Two Across" => "横向两格",
        "Two Down" => "纵向两格",
        "Ukrainian" => "乌克兰文",
        "Underwater" => "水下",
        "Untitled" => "未命名",
        "Up" => "向上",
        "Up and Down" => "上下",
        "Up or down by semitones, the length untouched." => "按半音升降音调，保持时长不变。",
        "Urdu" => "乌尔都文",
        "VHS" => "录像带",
        "VHS Tracking" => "录像带磁轨",
        "Vaporwave" => "蒸汽波",
        "Vast stadium echoes and reverberations across a massive arena." => {
            "模拟大型体育场中宽广的回声与混响。"
        }
        "Veryfast" => "快速",
        "Vibe" => "氛围",
        "Vibrance" => "自然饱和度",
        "Video" => "视频",
        "Vietnamese" => "越南文",
        "View" => "视图",
        "Vignette" => "暗角",
        "Vintage" => "复古",
        "Vinyl" => "黑胶",
        "Vivid" => "鲜艳",
        "Vivid Landscape" => "鲜艳风景",
        "Voice" => "人声",
        "Walnut" => "胡桃",
        "Warm" => "暖色",
        "Warm and saturated, the appetising push every food shot wants." => {
            "增强暖色与饱和度，适合美食画面。"
        }
        "Warm, vintage turntable character with band-limited sound." => {
            "模拟温暖、复古且频带受限的黑胶唱片音色。"
        }
        "Warmth" => "暖调",
        "Water" => "水色",
        "Water and sky turned aquamarine and brightened, sand and skin left warm and clean. The beach-day look creators reach for first." => {
            "提亮水面和天空的海蓝色，同时保留温暖的肤色。"
        }
        "Wear" => "磨损",
        "Western" => "西部",
        "Wet Street" => "湿润街道",
        "Wheels" => "色轮",
        "Whip Pan" => "甩镜",
        "Whisper" => "耳语",
        "White" => "白色",
        "White Balance" => "白平衡",
        "Whites" => "白色区域",
        "Whitewash" => "泛白",
        "Whitewash's warm twin: the same soft matte with cream in the whites and a little gold in the middle. Interiors and morning light." => {
            "加入奶油色白部、暖色中间调和柔和哑光。"
        }
        "Wiggle" => "扭动",
        "Window Seat" => "靠窗座位",
        "Winter Cool" => "冬日清冷",
        "Wipe" => "擦除",
        "Your phone's own voice: instant, in its language, with nothing to download." => {
            "使用手机系统语音服务，支持的语言取决于设备，无需下载模型。"
        }
        "Zoo" => "动物园",
        "Zoom" => "缩放",
        "Zoom Blur" => "缩放模糊",
        "Zoom Pulse" => "缩放脉冲",
        "Zoom Punch" => "缩放冲击",
        "Zoom in" => "放大",
        "Zoom out" => "缩小",
        "saved" => "已保存",
        "unsaved changes" => "有未保存的更改",
        "A broken signal: blocks of the picture jump sideways, lines tear, colours slip apart and scan lines show." => {
            "模拟故障信号的画面跳动、条纹撕裂、色彩分离和扫描线。"
        }
        "A rush towards a point, as if the lens zoomed during the shot." => {
            "朝指定点快速缩放，形成镜头推进般的拖影。"
        }
        "One burst of light when the clip or layer starts, fading back to the picture. Drop it on the beat." => {
            "在片段起点加入一次强光闪烁，再逐渐恢复画面，适合节拍重音。"
        }
        "Warm light spilling in at the edges of the frame, drifting and swelling slowly as on film that let the light in." => {
            "暖光从画面边缘缓慢漂移和扩散，模拟胶片漏光。"
        }
        "Cancelled" => "已取消",
        "Canceled" => "已取消",
        "cancelled" => "已取消",
        _ => text,
    }
}

/// Only the exact default timeline naming pattern is adapted for display.
pub(crate) fn timeline_name(text: &str) -> String {
    if let Some(number) = text.strip_prefix("Timeline ") {
        if !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()) {
            return format!("时间线 {number}");
        }
    }
    text.to_owned()
}

pub(crate) fn display(text: &str) -> String {
    builtin(text).to_owned()
}

/// Friendly screen text; callers keep the original diagnostic in the log.
pub(crate) fn error(text: &str) -> String {
    if let Some(details) = text.strip_prefix("That edit would leave the project broken: ") {
        if details
            .trim_end_matches('.')
            .split("; ")
            .all(|part| part.ends_with(": NothingBeneath"))
        {
            return "转场下方没有素材，请先添加视频或图片。此次操作未执行，工程内容未改变。".into();
        }
        return "该操作不符合工程约束，已取消，工程内容未改变。请查看日志了解详细原因。".into();
    }
    if text.starts_with("The ") && text.ends_with(" is no longer there.") {
        return "选中的内容已不存在，请重新选择。".into();
    }
    let translated = display(text);
    if translated != text || text.chars().any(|c| ('\u{3400}'..='\u{9fff}').contains(&c)) {
        return translated;
    }
    if text.contains("Permission denied") || text.contains("Access is denied") {
        return "没有访问权限，请检查文件和文件夹权限后重试。".into();
    }
    if text.contains("No such file") || text.contains("cannot find the file") {
        return "找不到所需文件，请确认文件位置或重新链接素材。".into();
    }
    if text.contains("timed out") || text.contains("timeout") {
        return "操作超时，请检查网络或稍后重试。".into();
    }
    if text.chars().any(|c| c.is_ascii_alphabetic()) {
        return "操作未能完成，请点击“显示日志”查看详细原因。".into();
    }
    text.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transition_refusal_is_specific_and_does_not_claim_corruption() {
        let message = error("That edit would leave the project broken: c7: NothingBeneath.");
        assert!(message.contains("转场下方没有素材"));
        assert!(message.contains("工程内容未改变"));
        assert!(!message.contains("损坏"));
        let mixed =
            error("That edit would leave the project broken: c7: NothingBeneath; c8: Overlap.");
        assert!(mixed.contains("工程约束"));
    }
    #[test]
    fn builtins_and_default_names_are_translated_without_renaming_custom_content() {
        assert_eq!(display("Blur Dissolve"), "模糊溶解");
        assert_eq!(display("saved"), "已保存");
        assert_eq!(timeline_name("Timeline 12"), "时间线 12");
        assert_eq!(timeline_name("Clean"), "Clean");
        assert_eq!(timeline_name("Timeline 12 final"), "Timeline 12 final");
        assert_eq!(display("concat.blur-dissolve"), "concat.blur-dissolve");
        assert_eq!(display("My film.mov"), "My film.mov");
        assert_eq!(display(""), "");
    }
    #[test]
    fn chinese_and_known_refusals_remain_actionable() {
        assert_eq!(error("没有可用素材"), "没有可用素材");
        assert_eq!(error("There is no timeline open."), "请先打开一条时间线。");
        assert!(error("request timed out").contains("超时"));
        assert!(error("decoder failed with unknown error").contains("显示日志"));
        assert_eq!(error(""), "");
    }
}
