use serenity::builder::CreateButton;

pub fn prev_next_buttons(prefix: &str, page: usize, total: usize) -> Vec<CreateButton> {
    vec![
        CreateButton::new(format!("{prefix}:prev:{page}")).label("Prev").disabled(page == 0),
        CreateButton::new(format!("{prefix}:next:{page}")).label("Next").disabled(page + 1 >= total),
    ]
}
