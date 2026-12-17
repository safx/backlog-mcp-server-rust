crate::color::define_color! {
    /// Represents valid colors for statuses in Backlog.
    /// These are the only colors supported by the Backlog API for statuses.
    pub enum StatusColor ("status") {
        Red => ("red", "#ea2c00"),
        Coral => ("coral", "#e87758"),
        Pink => ("pink", "#e07b9a"),
        LightPurple => ("light-purple", "#868cb7"),
        Blue => ("blue", "#3b9dbd"),
        Green => ("green", "#4caf93"),
        LightGreen => ("light-green", "#b0be3c"),
        Orange => ("orange", "#eda62a"),
        Magenta => ("magenta", "#f42858"),
        DarkGray => ("dark-gray", "#393939"),
    }
}
