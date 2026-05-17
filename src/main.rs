use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Write};

#[derive(Debug, Clone, PartialEq)]
enum State {
    Title,
    Game,
    Result,
}

struct GameData {
    state: State,
    final_time: f32,
    miss_count: u32,
}

struct Prefecture {
    name: String,
    polygons: Vec<Vec<Vec2>>, 
    is_solved: bool,
}

struct PopUp {
    text: String,
    pos: Vec2,
    spawn_time: f64,
}

#[derive(Serialize, Deserialize, Clone)]
struct ScoreEntry {
    time: f32,
}

#[derive(Serialize, Deserialize, Clone)]
struct Ranking {
    scores: Vec<ScoreEntry>,
}

fn project_mercator(lon: f32, lat: f32, center_lon: f32, center_lat: f32, scale: f32) -> Vec2 {
    let x = (lon - center_lon) * scale;
    let y = -(lat - center_lat) * scale * 1.2; 
    Vec2::new(x, y)
}

fn polygon_contains(poly: &[Vec2], point: Vec2) -> bool {
    let mut contains = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        if (poly[i].y > point.y) != (poly[j].y > point.y)
            && (point.x < (poly[j].x - poly[i].x) * (point.y - poly[i].y) / (poly[j].y - poly[i].y) + poly[i].x)
        {
            contains = !contains;
        }
        j = i;
    }
    contains
}

fn update_ranking(new_time: f32) -> Ranking {
    let path = "ranking.json";
    let mut ranking = if std::path::Path::new(path).exists() {
        let mut file = File::open(path).unwrap();
        let mut contents = String::new();
        file.read_to_string(&mut contents).unwrap();
        serde_json::from_str(&contents).unwrap_or(Ranking { scores: vec![] })
    } else {
        Ranking { scores: vec![] }
    };

    ranking.scores.push(ScoreEntry { time: new_time });
    ranking.scores.sort_by(|a, b| a.time.partial_cmp(&b.time).unwrap());
    if ranking.scores.len() > 5 {
        ranking.scores.resize(5, ScoreEntry { time: 0.0 });
    }

    let json_str = serde_json::to_string(&ranking).unwrap();
    let mut file = File::create(path).unwrap();
    file.write_all(json_str.as_bytes()).unwrap();
    ranking
}

fn load_geojson() -> Vec<Prefecture> {
    let mut prefectures = vec![];
    let path = "japan.geojson";
    
    if !std::path::Path::new(path).exists() {
        return vec![
            Prefecture { name: "北海道".to_string(), polygons: vec![vec![Vec2::new(100.0, -100.0), Vec2::new(200.0, -100.0), Vec2::new(150.0, -150.0)]], is_solved: false },
            Prefecture { name: "東京都".to_string(), polygons: vec![vec![Vec2::new(0.0, 100.0), Vec2::new(100.0, 100.0), Vec2::new(50.0, 50.0)]], is_solved: false },
        ];
    }

    let mut file = File::open(path).unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    let json: serde_json::Value = serde_json::from_str(&contents).unwrap();

    let center_lon = 138.0;
    let center_lat = 37.0;
    let scale = 1500.0;

    if let Some(features) = json["features"].as_array() {
        for feature in features {
            let name = feature["properties"]["name"].as_str().unwrap_or("不明").to_string();
            let geom_type = feature["geometry"]["type"].as_str().unwrap_or("");
            let mut polygons = vec![];

            if geom_type == "Polygon" {
                if let Some(coords) = feature["geometry"]["coordinates"][0].as_array() {
                    let mut poly = vec![];
                    for p in coords {
                        let lon = p[0].as_f64().unwrap() as f32;
                        let lat = p[1].as_f64().unwrap() as f32;
                        poly.push(project_mercator(lon, lat, center_lon, center_lat, scale));
                    }
                    polygons.push(poly);
                }
            } else if geom_type == "MultiPolygon" {
                if let Some(multi_coords) = feature["geometry"]["coordinates"].as_array() {
                    for coords in multi_coords {
                        if let Some(sub_coords) = coords[0].as_array() {
                            let mut poly = vec![];
                            for p in sub_coords {
                                let lon = p[0].as_f64().unwrap() as f32;
                                let lat = p[1].as_f64().unwrap() as f32;
                                poly.push(project_mercator(lon, lat, center_lon, center_lat, scale));
                            }
                            polygons.push(poly);
                        }
                    }
                }
            }
            prefectures.push(Prefecture { name, polygons, is_solved: false });
        }
    }
    prefectures
}

#[macroquad::main("47都道府県クイズ")]
async fn main() {
    // 日本語フォントの読み込み
    // ルートフォルダに "font.ttf" を置いておく必要があります
    let font = load_file("MSGOTHIC.TTF").await;
    let jp_font = match font {
        Ok(bytes) => Some(load_ttf_font_from_bytes(&bytes).unwrap()),
        Err(_) => None, // フォントがない場合はNone（四角に戻る）
    };

    let mut data = GameData {
        state: State::Title,
        final_time: 0.0,
        miss_count: 0,
    };

    let mut prefectures = load_geojson();
    let mut question_indices: Vec<usize> = (0..prefectures.len()).collect();
    let mut current_idx = 0;
    let mut game_start_time = 0.0;
    let mut popups: Vec<PopUp> = vec![];
    let mut ranking = Ranking { scores: vec![] };

    let map_offset = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);

    loop {
        clear_background(Color::new(0.1, 0.1, 0.15, 1.0));

        match data.state {
            State::Title => {
                // draw_text_ex を使って日本語フォントを適用
                draw_text_ex("47都道府県当てゲーム", screen_width() / 2.0 - 180.0, screen_height() / 2.0 - 20.0, 
                    TextParams { font_size: 40, font: jp_font.as_ref(), color: WHITE, ..Default::default() });
                
                draw_text_ex("クリックしてスタート", screen_width() / 2.0 - 100.0, screen_height() / 2.0 + 40.0, 
                    TextParams { font_size: 20, font: jp_font.as_ref(), color: YELLOW, ..Default::default() });

                if is_mouse_button_pressed(MouseButton::Left) {
                    for p in &mut prefectures { p.is_solved = false; }
                    question_indices = (0..prefectures.len()).collect();
                    let mut seed = get_time() as u32;
                    for i in (1..question_indices.len()).rev() {
                        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
                        let j = (seed % (i as u32 + 1)) as usize;
                        question_indices.swap(i, j);
                    }

                    data.miss_count = 0;
                    current_idx = 0;
                    game_start_time = get_time();
                    data.state = State::Game;
                }
            }
            State::Game => {
                let current_time = get_time();
                let (mx, my) = mouse_position();
                let mouse_pos = Vec2::new(mx, my);

                let target_name = if current_idx < question_indices.len() {
                    prefectures[question_indices[current_idx]].name.clone()
                } else {
                    "".to_string()
                };

                let mut clicked_pref_idx: Option<usize> = None;
                for (idx, pref) in prefectures.iter().enumerate() {
                    let mut is_hover = false;
                    
                    for poly in &pref.polygons {
                        if polygon_contains(poly, mouse_pos - map_offset) {
                            is_hover = true;
                        }
                    }

                    let color = if pref.is_solved { SKYBLUE } else if is_hover { YELLOW } else { WHITE };

                    for poly in &pref.polygons {
                        for i in 0..poly.len() {
                            let p1 = poly[i] + map_offset;
                            let p2 = poly[(i + 1) % poly.len()] + map_offset;
                            draw_line(p1.x, p1.y, p2.x, p2.y, 1.5, color);
                        }
                    }

                    if is_hover && is_mouse_button_pressed(MouseButton::Left) && !pref.is_solved {
                        clicked_pref_idx = Some(idx);
                    }
                }

                if let Some(idx) = clicked_pref_idx {
                    if prefectures[idx].name == target_name {
                        prefectures[idx].is_solved = true;
                        popups.push(PopUp { text: "正解！".to_string(), pos: mouse_pos, spawn_time: current_time });
                        current_idx += 1;

                        if current_idx >= prefectures.len() {
                            data.final_time = (get_time() - game_start_time) as f32;
                            ranking = update_ranking(data.final_time);
                            data.state = State::Result;
                        }
                    } else {
                        data.miss_count += 1;
                        popups.push(PopUp { text: prefectures[idx].name.clone(), pos: mouse_pos, spawn_time: current_time });
                    }
                }

                // UI表示
                draw_rectangle(0.0, 0.0, screen_width(), 70.0, Color::new(0.0, 0.0, 0.0, 0.8));
                draw_text_ex(&format!("{} を探してください ({}/{})", target_name, current_idx + 1, prefectures.len()), 20.0, 45.0, 
                    TextParams { font_size: 25, font: jp_font.as_ref(), color: WHITE, ..Default::default() });

                // ポップアップ描画
                popups.retain(|p| current_time - p.spawn_time < 1.0);
                for p in &popups {
                    let t = (current_time - p.spawn_time) as f32;
                    let y_offset = t * 60.0;
                    let alpha = 1.0 - t;
                    let c = if p.text == "正解！" { YELLOW } else { RED };
                    draw_text_ex(&p.text, p.pos.x, p.pos.y - y_offset, 
                        TextParams { font_size: 30, font: jp_font.as_ref(), color: Color::new(c.r, c.g, c.b, alpha), ..Default::default() });
                }
            }
            State::Result => {
                draw_text_ex("全問正解！", screen_width() / 2.0 - 80.0, 100.0, 
                    TextParams { font_size: 40, font: jp_font.as_ref(), color: GREEN, ..Default::default() });
                
                draw_text_ex(&format!("タイム: {:.2}秒 / ミス: {}回", data.final_time, data.miss_count), screen_width() / 2.0 - 150.0, 160.0, 
                    TextParams { font_size: 25, font: jp_font.as_ref(), color: WHITE, ..Default::default() });

                draw_text_ex("--- TOP 5 ---", screen_width() / 2.0 - 60.0, 230.0, 
                    TextParams { font_size: 25, font: jp_font.as_ref(), color: GRAY, ..Default::default() });
                
                for (i, entry) in ranking.scores.iter().enumerate() {
                    let is_new = (entry.time - data.final_time).abs() < 0.01;
                    let color = if is_new { ORANGE } else { WHITE };
                    draw_text_ex(&format!("第{}位: {:.2}s", i + 1, entry.time), screen_width() / 2.0 - 60.0, 270.0 + (i as f32 * 30.0), 
                        TextParams { font_size: 20, font: jp_font.as_ref(), color, ..Default::default() });
                }

                draw_text_ex("[スペースキー] でタイトルへ", screen_width() / 2.0 - 140.0, screen_height() - 50.0, 
                    TextParams { font_size: 20, font: jp_font.as_ref(), color: YELLOW, ..Default::default() });
                
                if is_key_pressed(KeyCode::Space) {
                    data.state = State::Title;
                }
            }
        }

        next_frame().await
    }
}