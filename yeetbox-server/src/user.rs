
#[derive(Clone, Debug)]
pub struct User {
    pub id: String, // TODO: Make this a smart string.
    pub storage_limit: usize,
}

impl User {

    pub fn from_id (id: String) -> Self {
        User {
            id,
            storage_limit: usize::MAX,
        }
    }

}
