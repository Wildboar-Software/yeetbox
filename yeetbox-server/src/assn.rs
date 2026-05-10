use std::time::SystemTime;
use crate::user::User;
use crate::types::FileSystemId;

/// Represents the application association state: in other words, the state of
/// the application-layer connection from the client.
#[derive(Clone, Debug)]
pub struct Association {
    /// Information about the user this association authenticated as.
    /// In other words: who is logged in on this connection.
    pub authz_user: Option<User>,

    /// The SASL string indicating the mechanism used for authentication.
    /// Even if SASL is not used for authentication, the authentication
    /// mechanism used shall be translated to an equivalent SASL mechanism
    /// string. For instance, if a plain password is used in some non-SASL
    /// authentication scheme, this string shall be set to "PLAIN".
    pub authn_mech: Option<String>,

    /// The time at which the association was authenticated.
    pub authn_time: Option<SystemTime>,

    /// The time at which this association was established.
    pub start_time: SystemTime,

    /// This is used for statefully navigating the file system tree. It is the
    /// last ID of the file system visited, so the server can provide the
    /// equivalent functionality of the `cd` and `pwd` Unix commands.
    ///
    /// This is not to insinuate that this is actually being used...
    pub location: Option<FileSystemId>,
}

impl Default for Association {

    fn default() -> Self {
        Association {
            authz_user: None,
            authn_mech: None,
            authn_time: None,
            start_time: SystemTime::now(),
            location: None,
        }
    }

}
