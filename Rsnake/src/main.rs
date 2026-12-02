// @author: YuZhangWang
// @date: 2022-10-16 13:28:54
// @link: https://yuzhang.wang/

mod colors;
mod draw;
mod game;
mod physics;
mod snake;

use draw::blocks_in_pixels;
use game::Game;
use piston_window::*;

const WINDOW_TITLE: &'static str = "rsnake";
const WIDTH: u32 = 25;
const HEIGHT: u32 = 25;

fn main() {
    // 定义窗口大小
    let size = [blocks_in_pixels(WIDTH), blocks_in_pixels(HEIGHT)];

    // 创建窗口
    let mut window: PistonWindow = WindowSettings::new(WINDOW_TITLE, size)
        .resizable(false)
        .build()
        .unwrap();

    // 查找资源文件夹
    let assets = find_folder::Search::ParentsThenKids(3, 3)
        .for_folder("assets")
        .unwrap();
    // 获取字体文件
    let ref font = assets.join("retro-gaming.ttf");
    // 获取渲染工厂
    let factory = window.factory.clone();
    // 创建文本渲染器
    let mut glyphs = Glyphs::new(font, factory, TextureSettings::new()).unwrap();

    // 创建游戏
    let mut main: Game = Game::new(WIDTH, HEIGHT);
    // 开始游戏
    main.start();

    // 循环获取窗口的事件
    while let Some(event) = window.next() {
        // 如果按下键盘按钮
        if let Some(Button::Keyboard(key)) = event.press_args() {
            // 调用main的key_down函数
            main.key_down(key);
        }

        // 绘制2D图形
        window.draw_2d(&event, |ctx, g| {
            // 清除背景
            clear(colors::BACKGROUND, g);
            // 绘制分数
            text::Text::new_color(colors::SCORE, 20)
                .draw(
                    main.get_score().to_string().as_ref(),
                    &mut glyphs,
                    &ctx.draw_state,
                    ctx.transform.trans(0.0, 20.0),
                    g,
                )
                .unwrap();
            // 绘制main
            main.draw(ctx, g);
        });

        // 更新
        event.update(|arg| {
            main.update(arg.dt);
        });
    }
}
